//! uwui drawn by its own renderer for Vulkan, on the device that the engine lends it: here the engine keeps
//! the contract of [`uwui_render::vulkan`], which asks of its host what Vulkan checks no more than it does.
//!
//! uwui counts frames, which its host numbers before it records them, where the engine numbers its
//! submissions as it sends them: each draw is thus a frame of its own, of a count that only its renderer has,
//! alone in a submission of its own.

use std::collections::{HashMap, VecDeque};
use std::ffi::c_char;
use std::iter::once;
use std::mem::ManuallyDrop;
use std::sync::Arc;

use ash::vk::{self, Handle};
use uwui::display::{DisplayList, ImageKey};
use uwui::text::Fonts;
use uwui_render::canvas::{Canvas, CanvasStats};
use uwui_render::vulkan::{
    DrawContext, GetInstanceProcAddr, ImageView, LentDevice, Target as Into, TargetFormat,
    UiRenderer,
};
use uwui_render::{Error, GLYPH_ATLAS_BUDGET, UiStats};

use super::commands::Commands;
use super::device::Device;
use super::{Image, Object, Target, Texture};
use crate::gpu::LossKind;
use crate::native::states::{Access, Use};
use crate::native::submissions::{Lost, Number};
use crate::render_target::TextureFormat;

/// What captures name the commands that draw an interface.
const LABEL: &str = "interface";

/// uwui's renderer, which its device destroys once the GPU has finished with it.
///
/// It is never dropped but so: a device whose work cannot be waited for is left open, with all that it holds.
pub(crate) struct Renderer(ManuallyDrop<Box<UiRenderer>>);

impl Renderer {
    /// Destroys it, and all that it made of the device: the GPU has finished what it recorded.
    pub(super) fn destroy(self) {
        drop(ManuallyDrop::into_inner(self.0));
    }
}

impl std::fmt::Debug for Renderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Renderer")
    }
}

/// An image that an interface shows.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Picture<'a> {
    Texture(&'a Texture),
    /// What a pass drew.
    Target(&'a Target),
}

impl Picture<'_> {
    fn view(self) -> ImageView {
        let image = match self {
            Self::Texture(texture) => texture.image,
            Self::Target(target) => target.image,
        };
        ImageView(image.view.as_raw())
    }

    /// Its use by the draw, if passes draw into it: a texture is always ready to be read.
    fn read(self) -> Option<Use<Image>> {
        match self {
            Self::Texture(_) => None,
            Self::Target(target) => Some(Use {
                image: target.image,
                access: Access::Read,
                replaces: false,
            }),
        }
    }
}

/// The draws of a renderer, each a frame of uwui's.
#[derive(Debug, Default)]
struct Frames {
    /// The number of the last begun.
    last: u64,
    /// The last that the GPU has finished, as uwui is told.
    finished: u64,
    /// Those that were sent and that it may not have finished, each with its submission, in their order.
    sent: VecDeque<(u64, Number)>,
}

impl Frames {
    /// Notes those that the GPU has finished.
    fn settle(&mut self, device: &Device) -> Result<(), Lost> {
        while let Some(&(frame, number)) = self.sent.front()
            && device.has_ended(number)?
        {
            self.finished = frame;
            self.sent.pop_front();
        }
        Ok(())
    }

    fn begin(&mut self) -> u64 {
        self.last += 1;
        self.last
    }
}

/// A frame while it is recorded: abandoned as this is dropped, by an error or a panic, unless it was sent.
struct Recording<'a> {
    renderer: &'a mut UiRenderer,
    frame: u64,
    sent: bool,
}

impl Drop for Recording<'_> {
    #[expect(
        unsafe_code,
        reason = "a call of uwui's, which cannot check what it asks"
    )]
    fn drop(&mut self) {
        if !self.sent {
            // SAFETY: the frame has one buffer of commands, which was not sent, and is not from now on: it
            // goes with the error or the panic that ends the draw. uwui was told of no later frame, since
            // each ends before the next begins.
            unsafe { self.renderer.abandon(self.frame) };
        }
    }
}

/// What draws interfaces into targets of one format, on a device.
#[derive(Debug)]
pub(crate) struct Painter {
    device: Arc<Device>,
    format: TargetFormat,
    /// There until the drop.
    renderer: Option<Renderer>,
    frames: Frames,
}

/// The format of a target in uwui's words, if it draws there.
pub(crate) fn target_format(format: TextureFormat) -> Option<TargetFormat> {
    match format {
        TextureFormat::Rgba8UnormSrgb => Some(TargetFormat::Rgba8UnormSrgb),
        TextureFormat::Bgra8UnormSrgb => Some(TargetFormat::Bgra8UnormSrgb),
        TextureFormat::Bgra8Unorm => Some(TargetFormat::Bgra8Unorm),
        TextureFormat::Rgba8Unorm => Some(TargetFormat::Rgba8Unorm),
        TextureFormat::Rgba16Float => Some(TargetFormat::Rgba16Float),
        TextureFormat::R8Unorm
        | TextureFormat::Bc7RgbaUnormSrgb
        | TextureFormat::Bc7RgbaUnorm
        | TextureFormat::Bc5RgUnorm
        | TextureFormat::Rg32Uint => None,
    }
}

impl Device {
    /// What uwui draws with.
    #[expect(unsafe_code, reason = "one type of function under two names")]
    fn lent(&self) -> LentDevice {
        let find = self.instance.entry.static_fn().get_instance_proc_addr;
        // SAFETY: the two types are one function pointer: `vk::Instance` is a transparent wrapper of a
        // pointer, as `*mut c_void` is one, and what they give is the same.
        let get_instance_proc_addr = unsafe {
            std::mem::transmute::<
                unsafe extern "system" fn(vk::Instance, *const c_char) -> vk::PFN_vkVoidFunction,
                GetInstanceProcAddr,
            >(find)
        };
        LentDevice {
            get_instance_proc_addr,
            instance: self.instance.raw.handle().as_raw(),
            physical_device: self.adapter.as_raw(),
            device: self.raw.handle().as_raw(),
            queue_family: self.queue_family,
        }
    }

    /// Does `attempt`, and once more if memory lacks, once the GPU has finished all its work and what nothing
    /// uses was given back: uwui asks the driver for memory of its own, beside what the engine keeps. It says
    /// so too of a draw past the [most](uwui_render::vulkan::MAX_DRAWS_IN_FLIGHT) that it has in flight.
    fn with_room<T>(&self, mut attempt: impl FnMut() -> Result<T, Error>) -> Result<T, Error> {
        match attempt() {
            Err(Error::OutOfMemory { .. }) => {}
            done => return done,
        }
        self.make_room().map_err(told)?;
        attempt()
    }

    /// `error`, that of a call of uwui's. The device is lost by one that says so, and by one that a call that
    /// is right never gives, as by those of the engine's own calls ([`refused`](Self::refused)).
    fn heard(&self, error: Error) -> Error {
        match error {
            Error::DeviceLost => {
                self.lost_by("drawing an interface", vk::Result::ERROR_DEVICE_LOST);
                Error::DeviceLost
            }
            Error::OutOfMemory { .. } | Error::Pipeline { .. } => error,
            other => {
                self.lose(
                    LossKind::Driver,
                    format!("drawing an interface failed: {other}"),
                );
                Error::DeviceLost
            }
        }
    }
}

/// A loss, which the device recorded, in uwui's words.
fn told(Lost: Lost) -> Error {
    Error::DeviceLost
}

impl Painter {
    /// What draws into targets of `format`.
    ///
    /// # Errors
    ///
    /// Nothing is made: memory lacks, the driver refuses the canvas's shader, or the device is lost, and says
    /// why.
    #[expect(
        unsafe_code,
        reason = "a call of uwui's, which cannot check what it asks"
    )]
    pub(crate) fn new(device: &Arc<Device>, format: TargetFormat) -> Result<Self, Error> {
        let lent = device.lent();
        let made = device.with_room(|| {
            // SAFETY: the handles are those of the device and of what it was made from, of Vulkan 1.3, by the
            // loader that found its functions; it holds them all until it closes. This module keeps the rest
            // of the contract, and gives the renderer to the device to drop it (`Drop`).
            unsafe { UiRenderer::new(&lent, format) }.map_err(|error| device.heard(error))
        })?;
        Ok(Self {
            device: Arc::clone(device),
            format,
            renderer: Some(Renderer(ManuallyDrop::new(Box::new(made)))),
            frames: Frames::default(),
        })
    }

    /// Draws `list` over what `target` holds, its texts with `fonts`, and the images of its keys as `pictures`
    /// has them: one that it has not is left out.
    ///
    /// The caller checked that the target is of the painter's format, that it and the pictures are of its
    /// device, that the target is none of them, and that each picture is one image of colors.
    ///
    /// # Errors
    ///
    /// As [`new`](Self::new): nothing is drawn.
    ///
    /// # Panics
    ///
    /// If the target is of a window, which took it back. If `fonts` are not those of the draws before.
    #[expect(
        unsafe_code,
        reason = "a call of uwui's, which cannot check what it asks"
    )]
    pub(crate) fn draw(
        &mut self,
        fonts: &Fonts,
        list: &DisplayList,
        pictures: &HashMap<ImageKey, Picture<'_>>,
        target: &Target,
    ) -> Result<UiStats, Error> {
        let view = |key| pictures.get(&key).map(|picture| picture.view());
        self.paint(target, pictures.values(), |renderer, context, into| {
            // SAFETY: as `paint` says.
            unsafe { renderer.draw(context, fonts, list, view, into) }
        })
    }

    /// Draws `canvas` over what `target` holds, `pictures` the images that its quads name by their index, as
    /// [`draw`](Self::draw) says.
    ///
    /// # Errors
    ///
    /// As [`draw`](Self::draw).
    ///
    /// # Panics
    ///
    /// As [`draw`](Self::draw), and if an item drawn reads an image that is not below `pictures.len()`.
    #[expect(
        unsafe_code,
        reason = "a call of uwui's, which cannot check what it asks"
    )]
    pub(crate) fn draw_canvas(
        &mut self,
        canvas: &Canvas,
        pictures: &[Picture<'_>],
        target: &Target,
    ) -> Result<CanvasStats, Error> {
        let views: Vec<_> = pictures.iter().map(|picture| picture.view()).collect();
        self.paint(target, pictures.iter(), |renderer, context, into| {
            // SAFETY: as `paint` says.
            unsafe { renderer.draw_canvas(context, canvas, &views, into) }
        })
    }

    /// Records with `record` a frame that draws over what `target` holds and shows `pictures`, then sends it.
    ///
    /// `record` calls a draw of the renderer's, with what it is given and the views of the pictures. What that
    /// asks holds:
    /// - the commands are recorded by this thread alone, outside of any pass, and are sent once, in the frame
    ///   that they are given, before the next frame begins, or that frame is abandoned;
    /// - the target and the pictures are ready for the pass, by the barriers recorded just before it, and wait
    ///   for all that the queue received before; they live until the GPU has finished the frame, for they
    ///   are held through the recording, which nothing dropped outruns;
    /// - the frames told finished are those whose submissions have ended, but those abandoned.
    pub(super) fn paint<'p, T>(
        &mut self,
        target: &Target,
        pictures: impl Iterator<Item = &'p Picture<'p>>,
        mut record: impl FnMut(&mut UiRenderer, &DrawContext, &Into) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let drawn = Use {
            image: target.image,
            access: Access::Drawn,
            replaces: false,
        };
        let read = pictures.filter_map(|picture| picture.read());
        let uses: Vec<_> = once(drawn).chain(read).collect();
        let (width, height) = target.size();
        let into = Into {
            image: target.image.raw.as_raw(),
            format: self.format,
            width,
            height,
            samples: 1,
            // What it holds is kept: zeros, if nothing drew there yet.
            fresh: false,
        };
        let device = Arc::clone(&self.device);
        let painted = device
            .with_room(|| self.frame(&uses, |renderer, context| record(renderer, context, &into)));
        device.collect();
        painted
    }

    /// Records a frame with `record`, after what `uses` need, and sends it.
    fn frame<T>(
        &mut self,
        uses: &[Use<Image>],
        record: impl FnOnce(&mut UiRenderer, &DrawContext) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let device = &self.device;
        self.frames.settle(device).map_err(told)?;
        let mut commands = Commands::begin(device, LABEL).map_err(told)?;
        let into = commands.uses(uses);
        let renderer = self.renderer.as_mut().expect("there until the drop");
        let mut recording = Recording {
            renderer: &mut renderer.0,
            frame: self.frames.begin(),
            sent: false,
        };
        let context = DrawContext {
            commands: into.as_raw(),
            frame: recording.frame,
            finished: self.frames.finished,
        };
        let drawn = record(recording.renderer, &context).map_err(|error| device.heard(error))?;
        let ready = commands.ready().map_err(told)?;
        // From here on the GPU may have it. If not, the device is lost, and nothing is drawn with it again.
        recording.sent = true;
        let number = {
            let _span = tracing::trace_span!("submit").entered();
            ready.send().map_err(told)?
        };
        self.frames.sent.push_back((recording.frame, number));
        Ok(drawn)
    }
}

impl Drop for Painter {
    fn drop(&mut self) {
        if let Some(renderer) = self.renderer.take() {
            let object = Object::Interface(renderer);
            // About what it holds: the pages of its glyphs.
            let submissions = &self.device.submissions;
            submissions.drop_later(object, GLYPH_ATLAS_BUDGET, None);
        }
    }
}
