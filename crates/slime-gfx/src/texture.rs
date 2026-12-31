//! Textures that shaders sample.

use slime_color::{linear_to_srgb8, srgb8_to_linear};
use std::borrow::Cow;
use std::sync::Arc;

use crate::backed::Backed;
use crate::error::GfxError;
use crate::gpu::{Gpu, LARGEST_STAGING};
use crate::native::own;
use crate::render_target::TextureFormat;
use crate::staged::{Staged, StagedCopy, StagingBuffer};

/// A texture that shaders sample through a bind group
/// ([`BindingResource::Texture`](crate::BindingResource::Texture)), with a
/// [`Sampler`](crate::Sampler): a two-dimensional image (`texture_2d<f32>` in WGSL), or a cube of
/// six square faces (`texture_cube<f32>`, created by [`Gpu::create_cube_texture`]) that shaders
/// read by direction.
///
/// It has levels of detail (mipmaps), each half the size of the one before: a texture minified on
/// screen is then read from the level that fits, instead of aliasing. [`Gpu::create_texture`]
/// computes every level down to one pixel; [`Gpu::create_texture_with_levels`] and
/// [`Gpu::create_cube_texture`] take the levels the caller gives.
///
/// Clones refer to the same texture, which is freed when the last clone is dropped and the GPU no
/// longer uses it.
#[derive(Clone, Debug)]
pub struct Texture {
    /// The identity of the device that created it, which each use checks.
    pub(crate) gpu: crate::gpu::GpuId,
    /// The view that shaders sample, which keeps the texture alive.
    pub(crate) view: View,
    width: u32,
    height: u32,
    format: TextureFormat,
    /// Whether it is a cube of six faces, rather than one image.
    pub(crate) cube: bool,
    /// The bytes of its levels.
    bytes: u64,
}

impl Texture {
    /// The bytes of its levels, every image of each: what it takes of the GPU's memory, before
    /// what the driver adds to align it.
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// The width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The format of the pixels.
    pub fn format(&self) -> TextureFormat {
        self.format
    }
}

impl Gpu {
    /// Creates a texture of `width` × `height` pixels holding `pixels`: rows from top to bottom,
    /// 4 bytes per pixel in the byte order of `format` (red, green, blue, alpha for the RGBA
    /// formats). Shaders read sRGB formats decoded to linear values, and linear formats as they
    /// are. The levels of detail are computed from `pixels`, each pixel the average of the pixels
    /// it covers in the level before, in linear light for the sRGB formats: two along a side of
    /// even length, three along a side of odd length (one along a side of one pixel), each
    /// weighted by how much of it the pixel covers, on the calling thread: about 70 ms for
    /// 2048 × 2048 sRGB pixels and 280 ms for 4096 × 4096 in a release build on the development
    /// machine. `label` names the texture in error messages and in GPU capture tools.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU's memory cannot hold it, and [`GfxError::DeviceLost`]
    /// once the device is lost ([`Gpu::check`]): nothing is created then.
    ///
    /// # Panics
    ///
    /// If `format` is `Rgba16Float`, `R8Unorm` or block-compressed, whose textures take levels the
    /// caller gives ([`Gpu::create_texture_with_levels`]), or holds integers, which only render
    /// targets take ([`TextureFormat::is_integer`]); if `width` or `height` is
    /// zero or larger than the device allows ([`Gpu::max_texture_dimension`], 8192 at least:
    /// the engine's floor); or if `pixels` does not hold `width * height * 4` bytes.
    #[track_caller]
    pub fn create_texture(
        &self,
        label: &str,
        width: u32,
        height: u32,
        format: TextureFormat,
        pixels: &[u8],
    ) -> Result<Texture, GfxError> {
        assert!(
            !format.is_integer(),
            "texture `{label}`: {format:?} holds integers, which only render targets take"
        );
        assert!(
            format != TextureFormat::Rgba16Float
                && format != TextureFormat::R8Unorm
                && !format.is_block_compressed(),
            "texture `{label}`: {format:?} textures take levels given by the caller \
             (Gpu::create_texture_with_levels)"
        );
        self.check_image_size("texture", label, width, height);
        let expected = width as usize * height as usize * 4;
        assert!(
            pixels.len() == expected,
            "texture `{label}` is {width}x{height} and needs {expected} bytes of pixels, but {} \
             were given",
            pixels.len()
        );
        // One level per halving of the larger side, down to one pixel.
        let count = u32::BITS - width.max(height).leading_zeros();
        let mut levels = vec![Level {
            width,
            height,
            pixels: Cow::Borrowed(pixels),
        }];
        while levels.len() < count as usize {
            let next = levels
                .last()
                .expect("the full-size level is there")
                .halved(format.is_srgb());
            levels.push(next);
        }
        let levels: Vec<&[u8]> = levels.iter().map(|level| &*level.pixels).collect();
        self.create_texture_from_levels(label, (width, height), 1, format, &levels)
    }

    /// Creates a two-dimensional texture of `width` × `height` pixels whose levels of detail the
    /// caller gives: `levels[0]` is the full-size image, each next one half the size of the one
    /// before, rounded down, and at least one pixel, as wgpu sizes levels; there may be fewer
    /// levels than down to one pixel, but at least one. Each level holds its rows from top to
    /// bottom, in the byte order of `format`: 1 byte per texel for `R8Unorm`, 4 for the other 8-bit
    /// formats, 8 for
    /// `Rgba16Float`, whose channels are half-precision floats, little-endian, as
    /// [`f32_to_f16`](crate::f32_to_f16) gives them. A block-compressed format holds rows of blocks
    /// of 4 × 4 texels instead, 16 bytes each, a level's width and height rounded up to whole
    /// blocks: a level of 2 × 1 texels is one block. Sampled like the textures of
    /// [`Gpu::create_texture`]; a sampler reads no level beyond the last given.
    ///
    /// The levels reach the GPU through buffers of the texture's own, of at most 256 MiB each,
    /// which the CPU writes, and copies that wgpu submits at once: creating a texture costs a submission,
    /// and does not hold up the submissions of other threads while the texels are written
    /// (ADR-0074). Every texture of this crate is created so.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU's memory cannot hold it, and [`GfxError::DeviceLost`]
    /// once the device is lost ([`Gpu::check`]): nothing is created then.
    /// [`GfxError::UnsupportedTexture`] for a block-compressed format on a GPU that cannot sample
    /// it ([`Gpu::can_sample_bc`]).
    ///
    /// # Panics
    ///
    /// If `width` or `height` is zero or larger than the device allows
    /// ([`Gpu::max_texture_dimension`]), or, for a block-compressed format, not a multiple of 4; if
    /// `format` holds integers, which only render targets take; if `levels` is empty or has more
    /// levels than down to one pixel; or if a level does not hold exactly its bytes.
    #[track_caller]
    pub fn create_texture_with_levels(
        &self,
        label: &str,
        width: u32,
        height: u32,
        format: TextureFormat,
        levels: &[&[u8]],
    ) -> Result<Texture, GfxError> {
        self.create_texture_from_levels(label, (width, height), 1, format, levels)
    }

    /// Creates a cube texture, whose six faces are squares of `size` × `size` pixels, with the
    /// levels of detail the caller gives, as [`Gpu::create_texture_with_levels`] takes them: each
    /// level holds the six faces one after the other, in wgpu's order, +X, −X, +Y, −Y, +Z, −Z, each
    /// face its rows from top to bottom. Shaders read it with a direction (`texture_cube<f32>` in
    /// WGSL, bound at a [`BindingType::CubeTexture`](crate::BindingType::CubeTexture) binding): the
    /// face is the axis along which the direction is longest, and on it the pixel at column `s`
    /// and row `t` (from 0 at the left or top edge to 1 at the right or bottom one) lies in the
    /// direction, for `sc = 2s − 1` and `tc = 2t − 1`:
    ///
    /// | Face | Direction |
    /// |---|---|
    /// | +X | (1, −tc, −sc) |
    /// | −X | (−1, −tc, sc) |
    /// | +Y | (sc, 1, tc) |
    /// | −Y | (sc, −1, −tc) |
    /// | +Z | (sc, −tc, 1) |
    /// | −Z | (−sc, −tc, −1) |
    ///
    /// the convention of Vulkan, Direct3D and Metal, which wgpu follows on every graphics API.
    /// Filtering blends pixels across the edges between faces.
    ///
    /// # Errors
    ///
    /// As [`Gpu::create_texture_with_levels`].
    ///
    /// # Panics
    ///
    /// As [`Gpu::create_texture_with_levels`], for a level holding six faces.
    #[track_caller]
    pub fn create_cube_texture(
        &self,
        label: &str,
        size: u32,
        format: TextureFormat,
        levels: &[&[u8]],
    ) -> Result<Texture, GfxError> {
        self.create_texture_from_levels(label, (size, size), 6, format, levels)
    }

    /// Creates a texture of `layers` images (1, or 6 for a cube) from the levels the caller
    /// gives, each level holding every image, and submits their copies at once.
    #[track_caller]
    fn create_texture_from_levels(
        &self,
        label: &str,
        (width, height): (u32, u32),
        layers: u32,
        format: TextureFormat,
        levels: &[&[u8]],
    ) -> Result<Texture, GfxError> {
        let (texture, staged) = self.stage_texture(
            label,
            (width, height, layers),
            format,
            levels,
            LARGEST_STAGING,
            |size| self.create_staging(label, size),
        )?;
        self.run_copies(label, staged)?;
        Ok(texture)
    }

    /// Creates a texture of `layers` images from `levels`, as [`Gpu::create_texture_with_levels`]
    /// checks them, and writes the levels into staging buffers of at most `largest` bytes each,
    /// which `staging(size)` gives: the texture, and each buffer with the copies that bring
    /// what it holds into the texture. The texels are written outside any lock of wgpu's, so that
    /// a thread that writes them does not hold up the thread that submits frames (ADR-0074).
    ///
    /// # Errors
    ///
    /// As [`Gpu::create_texture_with_levels`], and those of `staging`.
    ///
    /// # Panics
    ///
    /// As [`Gpu::create_texture_with_levels`].
    #[track_caller]
    pub(crate) fn stage_texture(
        &self,
        label: &str,
        (width, height, layers): (u32, u32, u32),
        format: TextureFormat,
        levels: &[&[u8]],
        largest: u64,
        mut staging: impl FnMut(u64) -> Result<StagingBuffer, GfxError>,
    ) -> Result<(Texture, Vec<Staged>), GfxError> {
        self.check_levels(label, (width, height, layers), format, levels)?;
        // The levels reach the texture through buffers that the CPU writes, then copies that the GPU
        // runs. wgpu's queue's own writes (`write_texture`) would copy them into its staging memory while
        // holding a lock that every submission takes (ADR-0074).
        let level_rows = level_rows(format, (width, height), levels.len());
        let (bands, sizes) = bands(&level_rows, layers, largest);
        let (copied, view) =
            self.create_empty_texture(label, (width, height, layers), format, levels.len() as u32)?;
        let mut staged = sizes
            .into_iter()
            .map(|size| {
                Ok(Staged {
                    buffer: staging(size)?,
                    copies: Vec::new(),
                })
            })
            .collect::<Result<Vec<Staged>, GfxError>>()?;
        // A level of a block-compressed format smaller than a block is copied as the whole block,
        // which wgpu sizes it to.
        let block = if format.is_block_compressed() { 4 } else { 1 };
        for band in bands {
            let (row, rows) = level_rows[band.level];
            let row = row as usize;
            let first = (band.layer * rows + band.first_row) as usize * row;
            let source = &levels[band.level][first..first + band.rows as usize * row];
            let Staged { buffer, copies } = &mut staged[band.buffer];
            let pitch = band.pitch as usize;
            self.write_staging(label, buffer, band.offset, (row, pitch), source)?;
            copies.push(StagedCopy::Band {
                texture: copied.clone(),
                band,
                width: (width >> band.level).max(1).next_multiple_of(block),
                block,
            });
        }
        let texture = Texture {
            gpu: self.id,
            view,
            width,
            height,
            format,
            cube: layers == 6,
            bytes: levels.iter().map(|level| level.len() as u64).sum(),
        };
        Ok((texture, staged))
    }

    /// Checks the size, the format and the levels of the texture `label`, of `layers` images.
    ///
    /// # Errors
    ///
    /// [`GfxError::UnsupportedTexture`], as [`Gpu::create_texture_with_levels`] says.
    ///
    /// # Panics
    ///
    /// As [`Gpu::create_texture_with_levels`].
    #[track_caller]
    fn check_levels(
        &self,
        label: &str,
        (width, height, layers): (u32, u32, u32),
        format: TextureFormat,
        levels: &[&[u8]],
    ) -> Result<(), GfxError> {
        self.check_image_size("texture", label, width, height);
        assert!(
            !format.is_integer(),
            "texture `{label}`: {format:?} holds integers, which only render targets take"
        );
        let full_chain = u32::BITS - width.max(height).leading_zeros();
        assert!(
            !levels.is_empty() && levels.len() <= full_chain as usize,
            "texture `{label}` is {width}x{height} and takes 1 to {full_chain} levels, but {} \
             were given",
            levels.len()
        );
        if format.is_block_compressed() {
            assert!(
                width.is_multiple_of(4) && height.is_multiple_of(4),
                "texture `{label}` is {width}x{height}: a texture of {format:?} is a whole number \
                 of blocks of 4x4 texels"
            );
            supports_bc(self.can_sample_bc(), self.adapter_name(), label)?;
        }
        let rows = level_rows(format, (width, height), levels.len());
        for (index, (bytes, (row, rows))) in levels.iter().zip(rows).enumerate() {
            let expected = u64::from(row) * u64::from(rows) * u64::from(layers);
            assert!(
                bytes.len() as u64 == expected,
                "level {index} of texture `{label}` is {}x{}x{layers} and needs {expected} bytes, but {} \
                 were given",
                (width >> index).max(1),
                (height >> index).max(1),
                bytes.len()
            );
        }
        Ok(())
    }

    /// Makes a texture of `layers` images, as [`check_levels`](Self::check_levels) checked it, that holds
    /// nothing yet: what copies write, and what shaders sample.
    ///
    /// # Errors
    ///
    /// As [`Gpu::create`] says.
    fn create_empty_texture(
        &self,
        label: &str,
        (width, height, layers): (u32, u32, u32),
        format: TextureFormat,
        levels: u32,
    ) -> Result<(Copied, View), GfxError> {
        let wgpu = match &self.way {
            Backed::Wgpu(wgpu) => wgpu,
            Backed::Own(device) => {
                let size = (width, height, layers);
                let make = || device.create_texture(label, size, format, levels);
                let texture = Arc::new(self.make(label, make)?);
                return Ok((Backed::Own(Arc::clone(&texture)), Backed::Own(texture)));
            }
        };
        let texture = self.create(label, || {
            wgpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: layers,
                },
                mip_level_count: levels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: format.to_wgpu(),
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        })?;
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(if layers == 6 {
                wgpu::TextureViewDimension::Cube
            } else {
                wgpu::TextureViewDimension::D2
            }),
            ..wgpu::TextureViewDescriptor::default()
        });
        Ok((Backed::Wgpu(texture), Backed::Wgpu(view)))
    }

    /// Makes `texture`, just made for `label`, all zeros until its copies run, for one whose copies do not go with the
    /// next submission. wgpu does so by itself.
    ///
    /// # Errors
    ///
    /// As [`Gpu::create`] says.
    pub(crate) fn zero_texture(&self, label: &str, texture: &Texture) -> Result<(), GfxError> {
        match &self.way {
            Backed::Wgpu(_) => Ok(()),
            Backed::Own(device) => self.make(label, || device.zero_texture(texture.view.own())),
        }
    }
}

/// What copies write of a texture.
type Copied = Backed<wgpu::Texture, Arc<own::Texture>>;
/// What shaders sample of it.
type View = Backed<wgpu::TextureView, Arc<own::Texture>>;

/// The bytes of a row, and the rows, of each of the first `levels` levels of an image of `width` × `height`
/// texels: rows of texels, or of blocks for a block-compressed format.
pub(crate) fn level_rows(
    format: TextureFormat,
    (width, height): (u32, u32),
    levels: usize,
) -> Vec<(u32, u32)> {
    (0..levels)
        .map(|level| format.rows((width >> level).max(1), (height >> level).max(1)))
        .collect()
}

impl Gpu {
    /// Whether the GPU can sample textures of the block-compressed formats
    /// ([`TextureFormat::is_block_compressed`]): whether it has BC texture compression. Every
    /// desktop GPU of Linux and Windows has it, and lavapipe and WARP too;
    /// `crates/slime-gfx/tests/blocks.rs` checks it on the drivers the tests run on.
    pub fn can_sample_bc(&self) -> bool {
        match &self.way {
            Backed::Wgpu(wgpu) => wgpu
                .device
                .features()
                .contains(wgpu::Features::TEXTURE_COMPRESSION_BC),
            Backed::Own(device) => device.samples_blocks,
        }
    }
}

/// Refuses the block-compressed texture `label` on the GPU `adapter` when it `can_sample` none.
fn supports_bc(can_sample: bool, adapter: &str, label: &str) -> Result<(), GfxError> {
    if can_sample {
        Ok(())
    } else {
        Err(GfxError::UnsupportedTexture {
            adapter: adapter.to_owned(),
            label: label.to_owned(),
        })
    }
}

/// One level of detail of a texture being created.
struct Level<'a> {
    width: u32,
    height: u32,
    pixels: Cow<'a, [u8]>,
}

impl Level<'_> {
    /// The next level: half the size, rounded down, as wgpu sizes levels; each pixel the average
    /// of the pixels of this level it covers, each counted by how much of it is covered (see
    /// [`footprints`]), so that every pixel of this level counts. sRGB values are averaged in
    /// linear light.
    fn halved(&self, srgb: bool) -> Level<'static> {
        let columns = footprints(self.width);
        let rows = footprints(self.height);
        let mut pixels = Vec::with_capacity(columns.len() * rows.len() * 4);
        for row in &rows {
            for column in &columns {
                let mut sum = [0.0f32; 4];
                for &(source_y, weight_y) in row {
                    for &(source_x, weight_x) in column {
                        let weight = weight_x * weight_y;
                        let start = ((source_y * self.width + source_x) * 4) as usize;
                        let pixel = &self.pixels[start..start + 4];
                        for (total, &value) in sum.iter_mut().zip(pixel).take(3) {
                            *total += weight
                                * if srgb {
                                    srgb8_to_linear(value)
                                } else {
                                    f32::from(value) / 255.0
                                };
                        }
                        sum[3] += weight * f32::from(pixel[3]) / 255.0;
                    }
                }
                for &average in &sum[..3] {
                    pixels.push(if srgb {
                        linear_to_srgb8(average)
                    } else {
                        unit_to_byte(average)
                    });
                }
                pixels.push(unit_to_byte(sum[3]));
            }
        }
        Level {
            width: columns.len() as u32,
            height: rows.len() as u32,
            pixels: Cow::Owned(pixels),
        }
    }
}

/// Along one side of a level, `size` pixels long: for each pixel of the next level, the pixels of
/// this one it covers, with their weights, which add up to 1. The next level has `size / 2`
/// pixels, and at least one.
///
/// A pixel of the next level spans `size / (size / 2)` pixels of this one, each weighted by the
/// part of the span it fills. Along an even side the span is two pixels: pixel `i` is the average
/// of pixels `2i` and `2i + 1`. Along an odd side of `2k + 1` pixels it is `2 + 1 / k` pixels:
/// pixel `i` takes pixels `2i`, `2i + 1` and `2i + 2`, weighted `k - i`, `k` and `i + 1` out of
/// `2k + 1`, so that the last pixel counts as much as the others. Along a side of one pixel, it
/// is that pixel.
fn footprints(size: u32) -> Vec<Vec<(u32, f32)>> {
    let half = size / 2;
    if size == 1 {
        vec![vec![(0, 1.0)]]
    } else if size.is_multiple_of(2) {
        (0..half)
            .map(|i| vec![(2 * i, 0.5), (2 * i + 1, 0.5)])
            .collect()
    } else {
        let weight = |share: u32| share as f32 / size as f32;
        (0..half)
            .map(|i| {
                vec![
                    (2 * i, weight(half - i)),
                    (2 * i + 1, weight(half)),
                    (2 * i + 2, weight(i + 1)),
                ]
            })
            .collect()
    }
}

/// A value between 0 and 1 as a byte, rounded.
fn unit_to_byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Where every copy of an upload starts in its buffer: at a multiple of 512 bytes, the placement
/// that Direct3D 12 asks of a copy's data on drivers without unrestricted pitches, where wgpu would
/// otherwise go through a buffer of its own.
const PLACEMENT: u64 = 512;

/// One copy of an upload: the rows `first_row..first_row + rows` of the image `layer` of the level
/// `level`, which the staging buffer `buffer` holds from `offset`, each row `pitch` bytes after the
/// one before. A row is a row of texels, or of blocks for a block-compressed format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Band {
    pub(crate) level: usize,
    pub(crate) layer: u32,
    pub(crate) first_row: u32,
    pub(crate) rows: u32,
    pub(crate) buffer: usize,
    pub(crate) offset: u64,
    pub(crate) pitch: u32,
}

/// How to upload levels of `layers` images each, whose rows `level_rows` gives (the bytes of a row,
/// and the rows), through staging buffers of at most `largest` bytes: the copies, and the size of
/// each buffer. Each row starts at a multiple of 256 bytes, as copies from a buffer ask, and each
/// copy at a multiple of [`PLACEMENT`]; an image too large for a buffer is cut into bands of rows.
pub(crate) fn bands(level_rows: &[(u32, u32)], layers: u32, largest: u64) -> (Vec<Band>, Vec<u64>) {
    let mut bands = Vec::new();
    let mut sizes = vec![0u64];
    for (level, &(row, rows)) in level_rows.iter().enumerate() {
        let pitch = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        // A row fits in a staging buffer of the floor's largest size: the widest, 16 384 half-float
        // texels on the GPUs the engine is checked on, takes 128 KiB. An uploader's budget may be
        // smaller, down to 64 KiB.
        let most = (largest / u64::from(pitch)).min(u64::from(rows)) as u32;
        assert!(
            most > 0,
            "a row of {pitch} bytes is larger than the staging buffers, of {largest} bytes"
        );
        for layer in 0..layers {
            let mut first_row = 0;
            while first_row < rows {
                let count = most.min(rows - first_row);
                let size = u64::from(pitch) * u64::from(count);
                let used = *sizes.last().expect("there is a buffer");
                let mut offset = used.next_multiple_of(PLACEMENT);
                if used > 0 && offset + size > largest {
                    sizes.push(0);
                    offset = 0;
                }
                *sizes.last_mut().expect("there is a buffer") = offset + size;
                bands.push(Band {
                    level,
                    layer,
                    first_row,
                    rows: count,
                    buffer: sizes.len() - 1,
                    offset,
                    pitch,
                });
                first_row += count;
            }
        }
    }
    (bands, sizes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "larger than the staging buffers")]
    fn a_row_larger_than_the_staging_buffers_is_refused() {
        bands(&[(65_537, 1)], 1, 65_536);
    }

    #[test]
    fn an_upload_is_cut_into_bands_that_fit_the_largest_buffer() {
        let band = |level, layer, first_row, rows, buffer, offset, pitch| Band {
            level,
            layer,
            first_row,
            rows,
            buffer,
            offset,
            pitch,
        };
        // Rows of 300 bytes start 512 bytes apart: a buffer of 2048 bytes holds four of them.
        // The second level's rows, of 100 bytes, start 256 bytes apart, after the first level's
        // last band, at the next multiple of 512.
        let (cut, sizes) = bands(&[(300, 6), (100, 3)], 1, 2048);
        assert_eq!(
            cut,
            [
                band(0, 0, 0, 4, 0, 0, 512),
                band(0, 0, 4, 2, 1, 0, 512),
                band(1, 0, 0, 3, 1, 1024, 256)
            ]
        );
        assert_eq!(sizes, [2048, 1792]);
        // Each image of a cube starts at a multiple of 512 bytes, whatever its size.
        let (cut, sizes) = bands(&[(64, 1)], 6, 1 << 20);
        let offsets: Vec<u64> = cut.iter().map(|band| band.offset).collect();
        assert_eq!(offsets, [0, 512, 1024, 1536, 2048, 2560]);
        assert_eq!(sizes, [2816]);
    }

    #[test]
    fn a_gpu_without_bc_compression_is_named_when_it_refuses_a_compressed_texture() {
        assert!(supports_bc(true, "RX", "rock").is_ok());
        let error = supports_bc(false, "Old GPU", "rock").expect_err("refused");
        assert_eq!(
            error.to_string(),
            "the GPU `Old GPU` cannot sample `rock`, a texture compressed in BC blocks"
        );
    }

    #[test]
    fn a_level_averages_four_pixels_in_linear_light() {
        // Black and white alternating: a linear average of 0.5, which sRGB encodes as 188.
        let level = Level {
            width: 2,
            height: 2,
            pixels: Cow::Borrowed(&[
                0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 255,
            ]),
        };
        assert_eq!(&*level.halved(true).pixels, &[188, 188, 188, 255]);
        assert_eq!(&*level.halved(false).pixels, &[128, 128, 128, 255]);
    }

    #[test]
    fn an_odd_side_is_filtered_over_all_its_pixels() {
        // Three pixels wide, one high: the one pixel of the next level covers all three, a third
        // each.
        let level = Level {
            width: 3,
            height: 1,
            pixels: Cow::Borrowed(&[0, 0, 0, 255, 100, 100, 100, 255, 200, 200, 200, 255]),
        };
        let halved = level.halved(false);
        assert_eq!((halved.width, halved.height), (1, 1));
        assert_eq!(&*halved.pixels, &[100, 100, 100, 255]);
    }

    #[test]
    fn the_last_row_and_column_of_an_odd_level_count() {
        // 3 × 3, white but for a black last column and last row: four ninths of white, 113.
        let mut pixels = Vec::new();
        for y in 0..3 {
            for x in 0..3 {
                let value = if x < 2 && y < 2 { 255 } else { 0 };
                pixels.extend([value, value, value, 255]);
            }
        }
        let level = Level {
            width: 3,
            height: 3,
            pixels: Cow::Owned(pixels),
        };
        let halved = level.halved(false);
        assert_eq!((halved.width, halved.height), (1, 1));
        assert_eq!(&*halved.pixels, &[113, 113, 113, 255]);
    }

    #[test]
    fn each_pixel_of_an_odd_side_counts_by_how_much_of_it_is_covered() {
        // Five pixels wide: the two pixels of the next level cover two and a half each. The
        // first takes the first two pixels wholly and half of the third; the second, the other
        // half and the last two. Weights 2/5, 2/5, 1/5 and 1/5, 2/5, 2/5.
        let values = [0, 50, 100, 150, 250];
        let pixels: Vec<u8> = values
            .iter()
            .flat_map(|&value| [value, value, value, 255])
            .collect();
        let level = Level {
            width: 5,
            height: 1,
            pixels: Cow::Owned(pixels),
        };
        let halved = level.halved(false);
        assert_eq!((halved.width, halved.height), (2, 1));
        // (0 * 2 + 50 * 2 + 100) / 5 = 40 and (100 + 150 * 2 + 250 * 2) / 5 = 180.
        assert_eq!(&*halved.pixels, &[40, 40, 40, 255, 180, 180, 180, 255]);
    }
    /// A cube of this side takes 4 GiB and a little more, which counted in 32 bits would come back
    /// to few bytes. The size is refused before anything is made, whatever the device's limits.
    #[test]
    #[should_panic(expected = "needs 4295301216 bytes, but 333920 were given")]
    fn the_bytes_of_a_large_cube_are_counted_whole() {
        let mut gpu = Gpu::new().expect("a GPU adapter must be available");
        gpu.limits = std::sync::Arc::new(wgpu::Limits {
            max_texture_dimension_2d: 16_384,
            ..wgpu::Limits::default()
        });
        let wrapped = vec![0; 333_920];
        let _ = gpu.create_cube_texture("cube", 13_378, TextureFormat::Rgba8Unorm, &[&wrapped]);
    }
}
