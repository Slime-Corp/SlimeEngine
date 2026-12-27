//! The canvas drawn with wgpu, recorded into its host's encoder
//! (`docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md`): its items kept in a
//! storage buffer, or in a texture where the device cannot read one in both stages of a pipeline.

use std::num::NonZeroU64;
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::Duration;

use super::{
    Canvas, CanvasStats, FRAME_SIZE, ITEM_SIZE, ITEM_VERTICES, MAX_CANVAS_ITEMS, WORD_SIZE,
    check_target, grown_size, items_within,
};
use crate::error::Error;
use crate::gpu::{DrawContext, within_checks, within_memory};

/// The canvas's shader, in WGSL, which [`CanvasRenderer::new`] compiles: `canvas.wgsl`, embedded in
/// the program when it is compiled. It reads the canvas's store through one function, `word`, which
/// the renderer appends to it as its device allows ([`ItemStore`]), so that the lines of an error
/// are those of this source.
pub const SHADER: &str = include_str!("../canvas.wgsl");

/// `word` from a storage buffer ([`ItemStore::Buffer`]).
const READ_BUFFER: &str = include_str!("../read_buffer.wgsl");

/// `word` from a texture ([`ItemStore::Texture`]).
const READ_TEXTURE: &str = include_str!("../read_texture.wgsl");

/// The label of the canvas's shader, which a shader's error names ([`Error::Shader`]'s
/// `label`).
const SHADER_LABEL: &str = "canvas.wgsl";

/// The width of the store's texture, in texels: the largest texture that every WebGL2 device
/// makes. `read_texture.wgsl`'s `STORE_ROW`.
const STORE_ROW: u32 = 2048;

/// Where a renderer keeps a canvas's items for its shader to read, chosen when it is made from what
/// its device allows, not from its backend
/// (`docs/adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md`). The items'
/// bytes, the draws and the CPU's work are the same with both: only the binding and the write
/// differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemStore {
    /// A storage buffer, which both stages of a pipeline read: on Vulkan, Direct3D 12 and Metal,
    /// and on GL where its vertex stage reads one.
    Buffer,
    /// A texture of `Rgba32Uint`, 2048 texels wide, a word of four 32-bit values a texel, floats
    /// as their bits: where a device cannot read a storage buffer in both stages, as WebGL2 and
    /// OpenGL ES 3.0, or one of OpenGL ES 3.1 that counts them in the fragment stage alone.
    Texture,
}

/// The store's GPU object, grown as canvases grow.
enum Store {
    /// The buffer, and its size in bytes.
    Buffer(Option<(wgpu::Buffer, u64)>),
    /// The texture and its view, and how many rows it may grow to: the device's largest texture.
    Texture(Option<(wgpu::Texture, wgpu::TextureView)>, u32),
}

/// What draws canvases into targets of one format: its pipeline, made from [`SHADER`] or from
/// the source that [`CanvasRenderer::set_shader`] gives, its layouts, its store, grown as canvases
/// grow, its sampler, an image for the items that read none, and its timer.
///
/// It holds wgpu objects of the device it was made with, and none of the device itself: after a
/// lost device, it is dropped before the device is replaced, and one made with the new device draws
/// again. On a lost device, it draws nothing and reports nothing: wgpu cannot be asked whether its
/// device is lost, and its host reports the loss.
pub struct CanvasRenderer {
    frame_layout: wgpu::BindGroupLayout,
    image_layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    pipeline: wgpu::RenderPipeline,
    /// The same shader, its items replacing what lies under them: a window's margins; made at the
    /// first canvas that draws a window, so that a program that draws none pays nothing for it.
    replacing: Option<wgpu::RenderPipeline>,
    /// The WGSL of the shader that the pipelines are made from: [`SHADER`], or the one that
    /// [`CanvasRenderer::set_shader`] gave.
    source: String,
    format: wgpu::TextureFormat,
    frame: wgpu::Buffer,
    /// The items, then the transforms that they name.
    store: Store,
    /// The most items that the store holds.
    max_items: usize,
    sampler: wgpu::Sampler,
    blank: wgpu::TextureView,
    /// Behind a lock, so that the canvas's renderer is shared between threads: a timer receives its
    /// times through a channel.
    timer: Option<Mutex<Timer>>,
    warned_of_items: bool,
}

impl CanvasRenderer {
    /// What draws canvases into targets of `format`, with `device`, its embedded shader,
    /// [`SHADER`], compiled; `queue` writes its first values. Its passes are timed where the device
    /// has wgpu's `TIMESTAMP_QUERY`. It keeps its items in a storage buffer where the device's
    /// limits allow one and the device accepts it in the vertex stage, a layout tried in an error
    /// scope of its own; in a texture otherwise ([`ItemStore`]).
    ///
    /// `format` is one that the canvas draws into: `Rgba8Unorm` or `Bgra8Unorm`, into which it
    /// writes colors already encoded as sRGB; their sRGB forms, which it draws into through a view
    /// without the encoding, which the device must allow (not on OpenGL ES nor WebGL2); or
    /// `Rgba16Float`, linear.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold its buffers, textures or queries,
    /// [`Error::Shader`] or [`Error::Pipeline`] if the device refuses its shader or its pipeline,
    /// as Direct3D 12's shader compiler may.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Result<Self, Error> {
        let (frame_layout, item_store) = frame_layout(device);
        let image_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("canvas image"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("canvas"),
            bind_group_layouts: &[Some(&frame_layout), Some(&image_layout)],
            immediate_size: 0,
        });
        let pipeline = pipeline(device, &pipeline_layout, format, item_store, SHADER, false)?;
        let (frame, blank, timer) = within_memory(device, "canvas", || {
            let frame = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("canvas"),
                size: FRAME_SIZE,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let blank = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("canvas blank"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let timer = device
                .features()
                .contains(wgpu::Features::TIMESTAMP_QUERY)
                .then(|| Timer::new(device, queue));
            (frame, blank, timer)
        })?;
        queue.write_texture(
            blank.as_image_copy(),
            &[255; 4],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("canvas"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        let (store, max_items) = match item_store {
            ItemStore::Buffer => (Store::Buffer(None), MAX_CANVAS_ITEMS),
            ItemStore::Texture => {
                let rows = device.limits().max_texture_dimension_2d;
                let words = u64::from(STORE_ROW) * u64::from(rows);
                (Store::Texture(None, rows), items_within(words))
            }
        };
        Ok(Self {
            frame_layout,
            image_layout,
            pipeline_layout,
            pipeline,
            replacing: None,
            source: SHADER.to_owned(),
            format,
            frame,
            store,
            max_items,
            sampler,
            blank: blank.create_view(&wgpu::TextureViewDescriptor::default()),
            timer: timer.map(Mutex::new),
            warned_of_items: false,
        })
    }

    /// Makes the pipeline again from `source`, the WGSL of a shader that replaces [`SHADER`], as a
    /// program that reloads its shaders while it runs asks, with `device`, the renderer's. A source
    /// that does not compile, or whose pipeline is refused, leaves the pipeline as it was: the
    /// canvas draws on with it. Its errors are caught in scopes of its own: they never reach the
    /// device's handler, nor a scope of its host. As for [`SHADER`], the renderer appends to it the
    /// function that reads its store, `word`, and the store's binding, `@group(0) @binding(1)`,
    /// which `source` must not declare.
    ///
    /// # Errors
    ///
    /// [`Error::Shader`] if the shader does not compile, labelled `canvas.wgsl`, with the line and
    /// column of the error; [`Error::Pipeline`] if its pipeline is refused.
    pub fn set_shader(&mut self, device: &wgpu::Device, source: &str) -> Result<(), Error> {
        self.pipeline = pipeline(
            device,
            &self.pipeline_layout,
            self.format,
            self.item_store(),
            source,
            false,
        )?;
        source.clone_into(&mut self.source);
        // Made again from the new source at the next canvas that draws a window.
        self.replacing = None;
        Ok(())
    }

    /// Where it keeps a canvas's items, as its device allows.
    pub fn item_store(&self) -> ItemStore {
        match self.store {
            Store::Buffer(_) => ItemStore::Buffer,
            Store::Texture(..) => ItemStore::Texture,
        }
    }

    /// The most items that one canvas draws with it: [`MAX_CANVAS_ITEMS`] from a storage buffer;
    /// from a texture, those that the device's largest texture holds, 466,033 in 2048 rows, at
    /// most [`MAX_CANVAS_ITEMS`].
    pub fn max_items(&self) -> usize {
        self.max_items
    }

    /// Records `canvas`, drawn over what `target` holds, into `context`'s encoder, in a pass of its
    /// own: after a frame's views, the interface over them (`docs/adr/0137-the-canvas.md`). A
    /// canvas that draws a window clears the target first, what views drew there included: a host
    /// draws no view into a window's image whose interface draws the window.
    /// `images` are the images that its quads name by their index ([`ImageId`]), each a view of a
    /// texture of the device: of one channel, `R8Unorm`, how much of each texel a shape covers,
    /// drawn in a color ([`ImageKind::Coverage`]); of colors, drawn as they are
    /// ([`ImageKind::Color`]), not multiplied by their alpha, decoded first if the view is sRGB.
    /// Texels are filtered before they are multiplied by their alpha: a transparent texel beside an
    /// opaque one lends it its color, so that a transparent texel should hold its neighbours'
    /// colors, or the edge between them darkens. A view drawn by an earlier pass, as an editor's
    /// viewport, is drawn so too.
    ///
    /// The target is any texture of the renderer's format: a window's image, or one that a panel
    /// shows. Into a target of an sRGB format, the canvas's colors mix as their sRGB values do, as
    /// design tools mix them: it draws through a view of the target without the encoding, its colors
    /// encoded first, which the target must allow, its format without sRGB among its view formats
    /// (`docs/adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md`); into
    /// `Rgba8Unorm` or `Bgra8Unorm`, they are written encoded the same way; into `Rgba16Float`,
    /// they mix linearly. The view is made at each draw, and
    /// kept by none.
    ///
    /// The queue writes the items before the host submits the encoder, which it does before this
    /// renderer draws again ([`DrawContext`]). Returns what it drew and the GPU time of an earlier
    /// canvas, the latest that came back once its encoder was submitted and the GPU finished it,
    /// which wgpu sees at a later submission.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold the canvas's items: nothing is recorded then.
    /// [`Error::Shader`] or [`Error::Pipeline`] if the device refuses the pipeline whose items
    /// replace what the target holds, made at the first canvas that draws a window: nothing is
    /// recorded then either.
    ///
    /// # Panics
    ///
    /// If `target` does not have the renderer's format, or holds several samples per pixel. If an
    /// item drawn reads an [`ImageId`] that is not below `images.len()`. wgpu refuses, through the
    /// device's handler or its host's scopes, a target that does not allow its view without sRGB,
    /// an object of another device, and a canvas that draws its own target as an image.
    ///
    /// [`ImageId`]: super::ImageId
    /// [`ImageKind::Coverage`]: super::ImageKind::Coverage
    /// [`ImageKind::Color`]: super::ImageKind::Color
    pub fn draw(
        &mut self,
        context: &mut DrawContext<'_>,
        canvas: &Canvas,
        images: &[&wgpu::TextureView],
        target: &wgpu::Texture,
    ) -> Result<CanvasStats, Error> {
        check_target(self.format, target.format(), target.sample_count());
        let drawn = canvas.drawn(self.max_items, images.len());
        let (count, left_out) = (drawn.count(), drawn.left_out);
        drawn.warn_of_items(self.max_items, &mut self.warned_of_items);
        let encode = encodes(self.format);
        let mut timer = self
            .timer
            .as_ref()
            .map(|timer| timer.lock().unwrap_or_else(PoisonError::into_inner));
        let gpu_time = timer.as_mut().and_then(|timer| timer.latest());
        if count == 0 {
            // A window's clear alone, which a program that draws nothing in it still shows.
            let passes = match drawn.clear(encode) {
                Some(color) => {
                    let view = target.create_view(&wgpu::TextureViewDescriptor {
                        label: Some("canvas target"),
                        format: Some(self.format.remove_srgb_suffix()),
                        ..wgpu::TextureViewDescriptor::default()
                    });
                    let _ = context
                        .encoder
                        .begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("canvas"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &view,
                                depth_slice: None,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: clear_with(color),
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            ..wgpu::RenderPassDescriptor::default()
                        });
                    1
                }
                None => 0,
            };
            return Ok(CanvasStats {
                left_out,
                gpu_time,
                passes,
                ..CanvasStats::default()
            });
        }
        let device = context.device;
        if drawn.replaces() && self.replacing.is_none() {
            self.replacing = Some(pipeline(
                device,
                &self.pipeline_layout,
                self.format,
                self.item_store(),
                &self.source,
                true,
            )?);
        }
        let written = drawn.store(encode);
        if !self.store.write(context, &written)? {
            return Ok(CanvasStats {
                left_out,
                gpu_time,
                ..CanvasStats::default()
            });
        };
        let frame = drawn.frame([target.width(), target.height()], encode);
        context.queue.write_buffer(&self.frame, 0, &frame);
        let frame_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("canvas"),
            layout: &self.frame_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.frame.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: match &self.store {
                        Store::Buffer(Some((buffer, _))) => buffer.as_entire_binding(),
                        Store::Texture(Some((_, view)), _) => {
                            wgpu::BindingResource::TextureView(view)
                        }
                        _ => unreachable!("written above"),
                    },
                },
            ],
        });
        let groups: Vec<wgpu::BindGroup> = drawn
            .batches
            .iter()
            .map(|batch| {
                let view = batch.image.map_or(&self.blank, |id| images[id.0 as usize]);
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("canvas image"),
                    layout: &self.image_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                    ],
                })
            })
            .collect();
        // An sRGB target is drawn into without its encoding, the shader encoding the colors, so
        // that they mix as sRGB values.
        let view = target.create_view(&wgpu::TextureViewDescriptor {
            label: Some("canvas target"),
            format: Some(self.format.remove_srgb_suffix()),
            ..wgpu::TextureViewDescriptor::default()
        });
        let timed = timer.as_mut().and_then(|timer| timer.take_slot());
        {
            let mut pass = context
                .encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("canvas"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: drawn.clear(encode).map_or(wgpu::LoadOp::Load, clear_with),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: timed.as_ref().map(TimedSlot::timestamp_writes),
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
            pass.set_bind_group(0, &frame_group, &[]);
            for (batch, group) in drawn.batches.iter().zip(&groups) {
                pass.set_pipeline(match &self.replacing {
                    Some(replacing) if batch.replaces => replacing,
                    _ => &self.pipeline,
                });
                pass.set_bind_group(1, group, &[]);
                let vertices = batch.items.start * ITEM_VERTICES..batch.items.end * ITEM_VERTICES;
                pass.draw(vertices, 0..1);
            }
        }
        if let Some(timed) = timed {
            timed.read_back(context.encoder);
        }
        Ok(CanvasStats {
            items: count,
            left_out,
            draws: drawn.batches.len(),
            passes: 1,
            gpu_time,
        })
    }
}

impl Store {
    /// Writes `bytes`, the items and the transforms, into the store, grown to hold them; `false`
    /// on a lost device, where a store made after the loss is invalid, and nothing is to be drawn.
    ///
    /// A store made anew is filled through a buffer's mapping, which a buffer made on a lost
    /// device refuses without a word, where the queue would refuse to write it with an error that
    /// no loss excuses; a texture is then copied from that buffer in the encoder. The queue writes
    /// a store made before.
    fn write(&mut self, context: &mut DrawContext<'_>, bytes: &[u8]) -> Result<bool, Error> {
        let device = context.device;
        let length = bytes.len() as u64;
        match self {
            Store::Buffer(buffer) => {
                let size = grown_size(length);
                if buffer.as_ref().is_none_or(|&(_, held)| held < size) {
                    let grown = within_memory(device, "canvas items", || {
                        device.create_buffer(&wgpu::BufferDescriptor {
                            label: Some("canvas items"),
                            size,
                            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                            mapped_at_creation: true,
                        })
                    })?;
                    let Ok(mut mapped) = grown.get_mapped_range_mut(..) else {
                        return Ok(false);
                    };
                    mapped.slice(..bytes.len()).copy_from_slice(bytes);
                    drop(mapped);
                    grown.unmap();
                    *buffer = Some((grown, size));
                } else {
                    let (held, _) = buffer.as_ref().expect("checked above");
                    context.queue.write_buffer(held, 0, bytes);
                }
                Ok(true)
            }
            Store::Texture(texture, max_rows) => {
                let used = rows(bytes.len()).map(|part| part.y + part.height).max();
                let height = used.unwrap_or(1).next_power_of_two().min(*max_rows);
                if let Some((held, _)) = texture.as_ref()
                    && held.height() >= height
                {
                    for part in rows(bytes.len()) {
                        context.queue.write_texture(
                            part.texel_copy(held),
                            &bytes[part.bytes.clone()],
                            part.layout(0),
                            part.extent(),
                        );
                    }
                    return Ok(true);
                }
                let (grown, staging) = within_memory(device, "canvas items", || {
                    let grown = device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("canvas items"),
                        size: wgpu::Extent3d {
                            width: STORE_ROW,
                            height,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Rgba32Uint,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                        view_formats: &[],
                    });
                    let staging = device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("canvas items staging"),
                        size: length,
                        usage: wgpu::BufferUsages::COPY_SRC,
                        mapped_at_creation: true,
                    });
                    (grown, staging)
                })?;
                // A texture made anew is filled through a buffer's mapping, as a buffer is, which a
                // device lost refuses without a word, then copied in the encoder.
                let Ok(mut mapped) = staging.get_mapped_range_mut(..) else {
                    return Ok(false);
                };
                mapped.copy_from_slice(bytes);
                drop(mapped);
                staging.unmap();
                for part in rows(bytes.len()) {
                    context.encoder.copy_buffer_to_texture(
                        wgpu::TexelCopyBufferInfo {
                            buffer: &staging,
                            layout: part.layout(part.bytes.start as u64),
                        },
                        part.texel_copy(&grown),
                        part.extent(),
                    );
                }
                let view = grown.create_view(&wgpu::TextureViewDescriptor::default());
                *texture = Some((grown, view));
                Ok(true)
            }
        }
    }
}

/// A part of the store's texture that one copy writes: rows of `STORE_ROW` texels, or the start
/// of one row.
struct Rows {
    /// The part's bytes in the store's.
    bytes: std::ops::Range<usize>,
    /// Its first row.
    y: u32,
    /// Its width and height, in texels.
    width: u32,
    height: u32,
}

/// The parts of the store's texture that `length` bytes fill: their full rows in one copy, then
/// the last row's start in another, so that no padding is written. Each row of 32 KiB keeps the
/// alignment that a copy from a buffer asks.
fn rows(length: usize) -> impl Iterator<Item = Rows> {
    let row = STORE_ROW as usize * WORD_SIZE as usize;
    let full = length / row;
    let rest = (length % row) / WORD_SIZE as usize;
    [
        Rows {
            bytes: 0..full * row,
            y: 0,
            width: STORE_ROW,
            height: full as u32,
        },
        Rows {
            bytes: full * row..length,
            y: full as u32,
            width: rest as u32,
            height: 1,
        },
    ]
    .into_iter()
    .filter(|part| !part.bytes.is_empty())
}

impl Rows {
    fn texel_copy<'t>(&self, texture: &'t wgpu::Texture) -> wgpu::TexelCopyTextureInfo<'t> {
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: 0,
                y: self.y,
                z: 0,
            },
            aspect: wgpu::TextureAspect::All,
        }
    }

    /// The layout of its bytes, from `offset`: a row's length given for several rows alone, whose
    /// 32 KiB keep the alignment that a copy from a buffer asks; a single row needs none.
    fn layout(&self, offset: u64) -> wgpu::TexelCopyBufferLayout {
        wgpu::TexelCopyBufferLayout {
            offset,
            bytes_per_row: (self.height > 1).then_some(STORE_ROW * WORD_SIZE as u32),
            rows_per_image: None,
        }
    }

    fn extent(&self) -> wgpu::Extent3d {
        wgpu::Extent3d {
            width: self.width,
            height: self.height,
            depth_or_array_layers: 1,
        }
    }
}

/// The layout of the frame's values and of the store, and the store it reads: a storage buffer
/// where the device's limits allow one and the device accepts it in the vertex stage, which a
/// device of OpenGL ES may refuse, its limits counting the fragment stage's alone; a texture
/// otherwise. The device has no downlevel flags to ask: the buffer's layout is tried in a scope of
/// its own, and refused, a texture's is made instead.
fn frame_layout(device: &wgpu::Device) -> (wgpu::BindGroupLayout, ItemStore) {
    let layout = |store: wgpu::BindGroupLayoutEntry| {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("canvas"),
            entries: &[
                buffer_entry(0, wgpu::BufferBindingType::Uniform, FRAME_SIZE),
                store,
            ],
        })
    };
    if device.limits().max_storage_buffers_per_shader_stage >= 1 {
        let (buffer, refused) = within_checks(device, || {
            layout(buffer_entry(
                1,
                wgpu::BufferBindingType::Storage { read_only: true },
                ITEM_SIZE,
            ))
        });
        if refused.is_none() {
            return (buffer, ItemStore::Buffer);
        }
    }
    let texture = layout(wgpu::BindGroupLayoutEntry {
        binding: 1,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Uint,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    });
    (texture, ItemStore::Texture)
}

/// A uniform or storage buffer of `size` bytes at least, at `binding`, which both stages read.
fn buffer_entry(
    binding: u32,
    ty: wgpu::BufferBindingType,
    size: u64,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: NonZeroU64::new(size),
        },
        count: None,
    }
}

/// A pipeline of the canvas, from the WGSL `source` and the reader of `store` appended to it, for
/// targets of `format`, which it draws into without their sRGB encoding if they have one: its items
/// lie over the target, or replace what it holds where `replacing`; the shader and the pipeline
/// checked in scopes of their own.
fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    store: ItemStore,
    source: &str,
    replacing: bool,
) -> Result<wgpu::RenderPipeline, Error> {
    let reader = match store {
        ItemStore::Buffer => READ_BUFFER,
        ItemStore::Texture => READ_TEXTURE,
    };
    let (module, error) = within_checks(device, || {
        device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(SHADER_LABEL),
            source: wgpu::ShaderSource::Wgsl(format!("{source}\n{reader}").into()),
        })
    });
    if let Some(error) = error {
        return Err(Error::Shader {
            label: SHADER_LABEL.to_owned(),
            message: error.to_string().trim_end().to_owned(),
        });
    }
    let (label, blend) = if replacing {
        ("canvas replacing", None)
    } else {
        (
            "canvas",
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        )
    };
    let (pipeline, error) = within_checks(device, || {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: format.remove_srgb_suffix(),
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    });
    match error {
        None => Ok(pipeline),
        Some(error) => Err(Error::Pipeline {
            label: label.to_owned(),
            message: error.to_string().trim_end().to_owned(),
        }),
    }
}

/// The load of a pass that clears its target with `color`, as the target mixes colors.
fn clear_with(color: [f32; 4]) -> wgpu::LoadOp<wgpu::Color> {
    let [r, g, b, a] = color.map(f64::from);
    wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a })
}

/// How many canvases can wait for their times: while that many do, the next ones go untimed.
const TIMER_SLOTS: usize = 4;

/// Times the canvas's passes: a timestamp written when a pass starts and ends, read back once the
/// GPU has finished it, so that nothing waits for the GPU. It never polls the device, on which
/// wgpu panics when the poll finds a lost Vulkan device: wgpu maps a readback once the encoder that
/// fills it is submitted ([`wgpu::CommandEncoder::map_buffer_on_submit`]), and gives it at a later
/// submission that finds the work done. A canvas whose encoder is dropped unsubmitted gives its
/// slot back untimed.
struct Timer {
    queries: wgpu::QuerySet,
    slots: Vec<Slot>,
    /// The slots whose readback came back, sent by wgpu's callbacks: mapped, or not.
    mapped: mpsc::Receiver<(usize, bool)>,
    sender: mpsc::Sender<(usize, bool)>,
    /// Nanoseconds per timestamp tick.
    period: f32,
    /// The time of the latest canvas whose time came back.
    latest: Option<Duration>,
}

/// The buffers of one timed canvas.
struct Slot {
    /// Where its two timestamps are resolved.
    resolve: wgpu::Buffer,
    /// Where they are copied for the CPU to read.
    readback: wgpu::Buffer,
    /// Whether a canvas has taken it and its time has not come back yet.
    in_flight: bool,
}

/// A slot taken by the canvas being recorded.
struct TimedSlot<'t> {
    timer: &'t Timer,
    index: usize,
}

impl Timer {
    /// A timer of the canvas's passes, created inside its caller's scope of memory.
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("canvas"),
            ty: wgpu::QueryType::Timestamp,
            count: 2 * TIMER_SLOTS as u32,
        });
        let size = u64::from(2 * wgpu::QUERY_SIZE);
        let slots = (0..TIMER_SLOTS)
            .map(|_| Slot {
                resolve: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("canvas timestamps"),
                    size,
                    usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                }),
                readback: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("canvas timestamps readback"),
                    size,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                }),
                in_flight: false,
            })
            .collect();
        let (sender, mapped) = mpsc::channel();
        Self {
            queries,
            slots,
            mapped,
            sender,
            period: queue.get_timestamp_period(),
            latest: None,
        }
    }

    /// The time of the latest canvas whose time came back, the slots that came back freed. Reading
    /// takes no time worth measuring and never waits for the GPU.
    fn latest(&mut self) -> Option<Duration> {
        while let Ok((index, mapped)) = self.mapped.try_recv() {
            let slot = &mut self.slots[index];
            if !mapped {
                slot.in_flight = false;
                continue;
            }
            match slot.readback.get_mapped_range(..) {
                Ok(bytes) => {
                    let timestamp = |at: usize| {
                        let bytes: [u8; 8] = bytes[at..at + 8].try_into().unwrap_or([0; 8]);
                        u64::from_le_bytes(bytes)
                    };
                    let ticks = timestamp(8).saturating_sub(timestamp(0));
                    let nanoseconds = ticks as f64 * f64::from(self.period);
                    self.latest = Some(Duration::from_nanos(nanoseconds as u64));
                }
                // wgpu maps a readback whose device was lost while its work ran, then refuses
                // it: destroyed, it is neither read, unmapped nor used again.
                Err(_) => {
                    tracing::debug!("a canvas's time could not be read back");
                    continue;
                }
            }
            slot.readback.unmap();
            slot.in_flight = false;
        }
        self.latest
    }

    /// A slot for the canvas being recorded, `None` while every slot waits for its time.
    fn take_slot(&mut self) -> Option<TimedSlot<'_>> {
        let index = self.slots.iter().position(|slot| !slot.in_flight)?;
        self.slots[index].in_flight = true;
        Some(TimedSlot { timer: self, index })
    }
}

impl TimedSlot<'_> {
    /// The timestamps that the canvas's pass writes, at its start and its end.
    fn timestamp_writes(&self) -> wgpu::RenderPassTimestampWrites<'_> {
        let first = 2 * self.index as u32;
        wgpu::RenderPassTimestampWrites {
            query_set: &self.timer.queries,
            beginning_of_pass_write_index: Some(first),
            end_of_pass_write_index: Some(first + 1),
        }
    }

    /// Records, after the pass, the copy of its timestamps into the slot's readback, mapped once
    /// `encoder` is submitted and the GPU has finished it.
    fn read_back(self, encoder: &mut wgpu::CommandEncoder) {
        let slot = &self.timer.slots[self.index];
        let first = 2 * self.index as u32;
        encoder.resolve_query_set(&self.timer.queries, first..first + 2, &slot.resolve, 0);
        encoder.copy_buffer_to_buffer(&slot.resolve, 0, &slot.readback, 0, None);
        let mut returned = Returned {
            sender: self.timer.sender.clone(),
            index: self.index,
        };
        encoder.map_buffer_on_submit(&slot.readback, wgpu::MapMode::Read, .., move |result| {
            returned.send(result.is_ok());
        });
    }
}

/// What gives a timed slot back to its timer: wgpu's callback once the readback is mapped, or its
/// drop, when the encoder is dropped without being submitted, which drops the callback uncalled.
struct Returned {
    sender: mpsc::Sender<(usize, bool)>,
    index: usize,
}

impl Returned {
    /// Gives the slot back, its readback mapped or not.
    fn send(&mut self, mapped: bool) {
        // The renderer may be gone by then: a slot that nobody reads is no loss.
        let _ = self.sender.send((self.index, mapped));
        // Sent once: the drop that follows sends nothing.
        self.index = usize::MAX;
    }
}

impl Drop for Returned {
    fn drop(&mut self) {
        if self.index != usize::MAX {
            let _ = self.sender.send((self.index, false));
        }
    }
}

/// Whether the canvas encodes its colors as sRGB before they mix, into a target of `format`: one
/// of sRGB, which it draws into without the encoding, or of 8 bits a channel without one, which
/// holds colors encoded
/// (`docs/adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md`).
fn encodes(format: wgpu::TextureFormat) -> bool {
    format.is_srgb()
        || matches!(
            format,
            wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm
        )
}

#[cfg(test)]
mod tests {
    use super::super::TRANSFORMS_SIZE;
    use super::*;

    /// The parts of the store's texture that `items` and the transforms fill: (first word, first
    /// row, width, height) of each.
    fn parts(items: usize) -> Vec<(usize, u32, u32, u32)> {
        let length = items * ITEM_SIZE as usize + TRANSFORMS_SIZE as usize;
        rows(length)
            .map(|part| {
                (
                    part.bytes.start / WORD_SIZE as usize,
                    part.y,
                    part.width,
                    part.height,
                )
            })
            .collect()
    }

    #[test]
    fn the_store_s_bytes_fill_whole_rows_then_the_start_of_one() {
        // 9 words an item and 2 of transforms: 227 items within a row's 2048 words.
        assert_eq!(parts(0), [(0, 0, 2, 1)]);
        assert_eq!(parts(227), [(0, 0, 2045, 1)]);
        // A row whole, then the start of the next.
        assert_eq!(parts(300), [(0, 0, 2048, 1), (2048, 1, 654, 1)]);
        // Rows whole and nothing more: 910 items and the transforms are 8192 words.
        assert_eq!(parts(910), [(0, 0, 2048, 4)]);
        assert_eq!(parts(911), [(0, 0, 2048, 4), (8192, 4, 9, 1)]);
    }
}
