//! The canvas of `uwui-render` drawn with wgpu, recorded into the encoder that the door lends
//! (`docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md`): its items kept in a
//! storage buffer. `uwui-render` gives the shader, the bytes that it reads and the draws (`uwui_render::parts`).

use std::borrow::Cow;
use std::num::NonZeroU64;
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::Duration;

use slime_gfx::{GfxError, wgpu};
use uwui_render::canvas::{Canvas, CanvasStats};
use uwui_render::parts::{Canvases, FRAME_SIZE, READ_BUFFER, SHADER};

use super::gpu::{DrawContext, within_checks, within_memory};

/// The label of the canvas's shader, which a shader's error names ([`GfxError::Shader`]'s
/// `label`).
const SHADER_LABEL: &str = "canvas.wgsl";

/// The bytes of a word of the store, the least that its binding holds.
const WORD_SIZE: u64 = 16;

/// The bytes that the store's buffer takes at least, 64 items: a canvas that grows little by little
/// makes it grow seldom.
const SMALLEST_BUFFER: u64 = 9216;

/// What draws canvases into targets of one format: its pipeline, made from [`SHADER`], its layouts,
/// its store, grown as canvases grow, its sampler, an image for the items that read none, and its
/// timer.
///
/// It holds wgpu objects of the device it was made with, and none of the device itself: after a
/// lost device, it is dropped before the device is replaced, and one made with the new device draws
/// again. On a lost device, it draws nothing and reports nothing: wgpu cannot be asked whether its
/// device is lost, and the door reports the loss.
pub struct CanvasRenderer {
    frame_layout: wgpu::BindGroupLayout,
    image_layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    pipeline: wgpu::RenderPipeline,
    /// The same shader, its items replacing what lies under them: a window's margins; made at the
    /// first canvas that draws a window, so that a program that draws none pays nothing for it.
    replacing: Option<wgpu::RenderPipeline>,
    /// The WGSL of the shader that the pipelines are made from: [`SHADER`], or the one that a test
    /// gave.
    source: Cow<'static, str>,
    format: wgpu::TextureFormat,
    /// What turns a canvas into what the shader reads, with the most items that the store holds.
    pub canvases: Canvases<wgpu::TextureFormat>,
    frame: wgpu::Buffer,
    /// The buffer of the items, then of the transforms that they name, and its size in bytes; made
    /// at the first canvas that draws an item.
    store: Option<(wgpu::Buffer, u64)>,
    sampler: wgpu::Sampler,
    blank: wgpu::TextureView,
    /// Behind a lock, so that the canvas's renderer is shared between threads: a timer receives its
    /// times through a channel.
    timer: Option<Mutex<Timer>>,
}

impl CanvasRenderer {
    /// What draws canvases into targets of `format`, with `device`, its embedded shader,
    /// [`SHADER`], compiled; `queue` writes its first values. Its passes are timed where the device
    /// has wgpu's `TIMESTAMP_QUERY`.
    ///
    /// `format` is one that the canvas draws into: `Rgba8Unorm` or `Bgra8Unorm`, into which it
    /// writes colors already encoded as sRGB; their sRGB forms, which it draws into through a view
    /// without the encoding, which the device must allow; or
    /// `Rgba16Float`, linear.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU cannot hold its buffers, textures or queries,
    /// [`GfxError::Shader`] or [`GfxError::Pipeline`] if the device refuses its shader or its
    /// pipeline, as Direct3D 12's shader compiler may.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Result<Self, GfxError> {
        let frame_layout = frame_layout(device);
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
        let pipeline = pipeline(device, &pipeline_layout, format, SHADER, false)?;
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
        Ok(Self {
            frame_layout,
            image_layout,
            pipeline_layout,
            pipeline,
            replacing: None,
            source: Cow::Borrowed(SHADER),
            format,
            // The most items that a canvas draws fit a buffer of every device.
            canvases: Canvases::new(format, encodes(format), u64::MAX),
            frame,
            store: None,
            sampler,
            blank: blank.create_view(&wgpu::TextureViewDescriptor::default()),
            timer: timer.map(Mutex::new),
        })
    }

    /// Makes the pipeline again from `source`, the WGSL of a shader that replaces [`SHADER`], with
    /// `device`, the renderer's: how the tests have a shader refused, which nothing else can. A source
    /// that does not compile, or whose pipeline is refused, leaves the pipeline as it was. As for
    /// [`SHADER`], the renderer appends to it the function that reads its store, `word`, and the
    /// store's binding, `@group(0) @binding(1)`, which `source` must not declare.
    ///
    /// # Errors
    ///
    /// [`GfxError::Shader`] if the shader does not compile, labelled `canvas.wgsl`, with the line and
    /// column of the error; [`GfxError::Pipeline`] if its pipeline is refused.
    #[cfg(test)]
    pub fn set_shader(&mut self, device: &wgpu::Device, source: &str) -> Result<(), GfxError> {
        self.pipeline = pipeline(device, &self.pipeline_layout, self.format, source, false)?;
        self.source = Cow::Owned(source.to_owned());
        // Made again from the new source at the next canvas that draws a window.
        self.replacing = None;
        Ok(())
    }

    /// Records `canvas`, drawn over what `target` holds, into `context`'s encoder, in a pass of its
    /// own: after a frame's views, the interface over them (`docs/adr/0137-the-canvas.md`). A
    /// canvas that draws a window clears the target first, what views drew there included: a program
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
    /// The queue writes the items before the encoder is submitted, which it is before this
    /// renderer draws again ([`DrawContext`]). Returns what it drew and the GPU time of an earlier
    /// canvas, the latest that came back once its encoder was submitted and the GPU finished it,
    /// which wgpu sees at a later submission.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU cannot hold the canvas's items: nothing is recorded then.
    /// [`GfxError::Shader`] or [`GfxError::Pipeline`] if the device refuses the pipeline whose items
    /// replace what the target holds, made at the first canvas that draws a window: nothing is
    /// recorded then either.
    ///
    /// # Panics
    ///
    /// If `target` does not have the renderer's format, or holds several samples per pixel. If an
    /// item drawn reads an [`ImageId`] that is not below `images.len()`. wgpu refuses, through the
    /// device's handler or the door's scopes, a target that does not allow its view without sRGB,
    /// an object of another device, and a canvas that draws its own target as an image.
    ///
    /// [`ImageId`]: uwui_render::canvas::ImageId
    /// [`ImageKind::Coverage`]: uwui_render::canvas::ImageKind::Coverage
    /// [`ImageKind::Color`]: uwui_render::canvas::ImageKind::Color
    pub fn draw(
        &mut self,
        context: &mut DrawContext<'_>,
        canvas: &Canvas,
        images: &[&wgpu::TextureView],
        target: &wgpu::Texture,
    ) -> Result<CanvasStats, GfxError> {
        let size = [target.width(), target.height()];
        let into = (target.format(), target.sample_count(), size);
        let drawn = self.canvases.pass(canvas, images.len(), into);
        let left_out = drawn.left_out;
        let mut timer = self
            .timer
            .as_ref()
            .map(|timer| timer.lock().unwrap_or_else(PoisonError::into_inner));
        let gpu_time = timer.as_mut().and_then(|timer| timer.latest());
        if drawn.items == 0 {
            // A window's clear alone, which a program that draws nothing in it still shows.
            let passes = match drawn.clear {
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
        if self.replacing.is_none() && drawn.draws.iter().any(|draw| draw.replaces) {
            self.replacing = Some(pipeline(
                device,
                &self.pipeline_layout,
                self.format,
                &self.source,
                true,
            )?);
        }
        let Some(store) = write(&mut self.store, context, &drawn.store)? else {
            return Ok(CanvasStats {
                left_out,
                gpu_time,
                ..CanvasStats::default()
            });
        };
        context.queue.write_buffer(&self.frame, 0, &drawn.frame);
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
                    resource: store.as_entire_binding(),
                },
            ],
        });
        let groups: Vec<wgpu::BindGroup> = drawn
            .draws
            .iter()
            .map(|draw| {
                let view = draw.image.map_or(&self.blank, |id| images[id.0 as usize]);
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
                            load: drawn.clear.map_or(wgpu::LoadOp::Load, clear_with),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: timed.as_ref().map(TimedSlot::timestamp_writes),
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
            pass.set_bind_group(0, &frame_group, &[]);
            for (draw, group) in drawn.draws.iter().zip(&groups) {
                pass.set_pipeline(match &self.replacing {
                    Some(replacing) if draw.replaces => replacing,
                    _ => &self.pipeline,
                });
                pass.set_bind_group(1, group, &[]);
                pass.draw(draw.vertices.clone(), 0..1);
            }
        }
        if let Some(timed) = timed {
            timed.read_back(context.encoder);
        }
        Ok(CanvasStats {
            items: drawn.items,
            left_out,
            draws: drawn.draws.len(),
            passes: 1,
            gpu_time,
        })
    }
}

/// Writes `bytes`, the items and the transforms, into `store`, grown to hold them, and gives its
/// buffer; `None` on a lost device, where a buffer made after the loss is invalid, and nothing is
/// to be drawn.
///
/// A buffer made anew is filled through its mapping, which one made on a lost device refuses without
/// a word, where the queue would refuse to write it with an error that no loss excuses. The queue
/// writes a buffer made before.
fn write<'s>(
    store: &'s mut Option<(wgpu::Buffer, u64)>,
    context: &DrawContext<'_>,
    bytes: &[u8],
) -> Result<Option<&'s wgpu::Buffer>, GfxError> {
    let size = (bytes.len() as u64)
        .next_power_of_two()
        .max(SMALLEST_BUFFER);
    if let Some((held, _)) = store.as_ref().filter(|&&(_, held)| held >= size) {
        context.queue.write_buffer(held, 0, bytes);
    } else {
        let grown = within_memory(context.device, "canvas items", || {
            context.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("canvas items"),
                size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: true,
            })
        })?;
        let Ok(mut mapped) = grown.get_mapped_range_mut(..) else {
            return Ok(None);
        };
        mapped.slice(..bytes.len()).copy_from_slice(bytes);
        drop(mapped);
        grown.unmap();
        *store = Some((grown, size));
    }
    Ok(store.as_ref().map(|(buffer, _)| buffer))
}

/// The layout of the frame's values and of the store, which both stages read.
fn frame_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("canvas"),
        entries: &[
            buffer_entry(0, wgpu::BufferBindingType::Uniform, FRAME_SIZE),
            buffer_entry(
                1,
                wgpu::BufferBindingType::Storage { read_only: true },
                WORD_SIZE,
            ),
        ],
    })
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

/// A pipeline of the canvas, from the WGSL `source` and the reader of the store appended to it, for
/// targets of `format`, which it draws into without their sRGB encoding if they have one: its items
/// lie over the target, or replace what it holds where `replacing`; the shader and the pipeline
/// checked in scopes of their own.
fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    source: &str,
    replacing: bool,
) -> Result<wgpu::RenderPipeline, GfxError> {
    let (module, error) = within_checks(device, || {
        device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(SHADER_LABEL),
            source: wgpu::ShaderSource::Wgsl(format!("{source}\n{READ_BUFFER}").into()),
        })
    });
    if let Some(error) = error {
        return Err(GfxError::Shader {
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
        Some(error) => Err(GfxError::Pipeline {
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
