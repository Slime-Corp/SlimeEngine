//! Images: those that passes draw into, and the textures, which copies fill.

use std::sync::Arc;

use ash::vk;

use super::device::{DEPTH_FORMAT, Device};
use super::memory::{Block, Purpose, Wanted};
use super::pipeline::{format, seen_as};
use super::{Held, Image, Object, Target, Texture, samples};
use crate::native::Failure;
use crate::native::memory::{Allocation, Kind};
use crate::native::writes::Blank;
use crate::render_target::TextureFormat;
use crate::texture::{Band, bands, level_rows};

/// The images of a cube.
const FACES: u32 = 6;

/// The bytes of the buffer of zeros from which the textures of blocks are filled.
const ZEROS: u64 = 1 << 20;

impl Image {
    /// Whether it holds depths, or colors.
    pub(super) fn is_depth(&self) -> bool {
        self.color.is_none()
    }

    /// All of it: each level of each layer.
    pub(super) fn whole(&self) -> vk::ImageSubresourceRange {
        vk::ImageSubresourceRange::default()
            .aspect_mask(if self.is_depth() {
                vk::ImageAspectFlags::DEPTH
            } else {
                vk::ImageAspectFlags::COLOR
            })
            .level_count(self.levels)
            .layer_count(self.layers)
    }

    fn color(&self) -> TextureFormat {
        self.color.expect("a texture holds colors")
    }

    /// The copy that brings `band` of it, a texture.
    fn region(&self, band: &Band) -> vk::BufferImageCopy {
        let format = self.color();
        let level = u32::try_from(band.level).expect("an image has few levels");
        let side = |size: u32| (size >> level).max(1);
        // The bytes of a block, and its side in texels; a texel is a block of one.
        let (bytes, _) = format.rows(1, 1);
        let block = if format.is_block_compressed() { 4 } else { 1 };
        let first = band.first_row * block;
        let signed = |texels: u32| i32::try_from(texels).expect("within an image");
        vk::BufferImageCopy::default()
            .buffer_offset(band.offset)
            .buffer_row_length(band.pitch / bytes * block)
            .image_subresource(
                vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .mip_level(level)
                    .base_array_layer(band.layer)
                    .layer_count(1),
            )
            .image_offset(vk::Offset3D {
                x: 0,
                y: signed(first),
                z: 0,
            })
            // Vulkan ends the last blocks of a level where the level ends.
            .image_extent(vk::Extent3D {
                width: side(self.width),
                height: (band.rows * block).min(side(self.height) - first),
                depth: 1,
            })
    }
}

impl Device {
    /// Makes an image of `width` × `height` pixels, of `color` or of depths, that passes draw into and that
    /// shaders read. Of one sample per pixel, its colors can be copied; `multisampled`, it is resolved, or
    /// read sample by sample. It is all zeros until something draws into it.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is made.
    pub(crate) fn create_target(
        self: &Arc<Self>,
        label: &str,
        (width, height): (u32, u32),
        color: Option<TextureFormat>,
        multisampled: bool,
    ) -> Result<Target, Failure> {
        let drawn = if color.is_none() {
            vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT
        } else if multisampled {
            vk::ImageUsageFlags::COLOR_ATTACHMENT
        } else {
            vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC
        };
        let shape = Image {
            color,
            width,
            height,
            multisampled,
            ..Image::default()
        };
        let (image, held) = self.create_image(label, shape, drawn, Kind::Target)?;
        Ok(Target {
            image,
            is_copied: color.is_some() && !multisampled,
            _held: Some(held),
        })
    }

    /// Makes a texture of `width` × `height` texels, of `layers` images, 1 or the 6 of a cube, with
    /// `levels` levels, which the caller checked. It holds anything until copies write all of it, which
    /// go with the next submission, or [zeros](Self::zero_texture).
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is made.
    pub(crate) fn create_texture(
        self: &Arc<Self>,
        label: &str,
        (width, height, layers): (u32, u32, u32),
        format: TextureFormat,
        levels: u32,
    ) -> Result<Texture, Failure> {
        let shape = Image {
            color: Some(format),
            width,
            height,
            levels,
            layers,
            ..Image::default()
        };
        let copied = vk::ImageUsageFlags::TRANSFER_DST;
        let (image, held) = self.create_image(label, shape, copied, Kind::Texture)?;
        Ok(Texture { image, held })
    }

    /// Fills `texture`, just made, with zeros before anything reads it or writes there.
    ///
    /// # Errors
    ///
    /// [`Failure`]: it holds anything.
    pub(crate) fn zero_texture(&self, texture: &Texture) -> Result<(), Failure> {
        if texture.image.color().is_block_compressed() {
            self.make_zeros()?;
        }
        let blank = vec![Blank::Texture(texture.image)];
        let next = self
            .submissions
            .write(texture.held.size, blank, Vec::new())?;
        self.follow_up(next);
        Ok(())
    }

    /// Makes an image as `shape` says, its names aside, that shaders read and that serves as `used`.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn create_image(
        self: &Arc<Self>,
        label: &str,
        shape: Image,
        used: vk::ImageUsageFlags,
        kind: Kind,
    ) -> Result<(Image, Held), Failure> {
        let format = shape.color.map_or(DEPTH_FORMAT, format);
        let cube = shape.layers == FACES;
        // An image of several samples is resolved into another, which uwui draws over.
        let drawn = kind == Kind::Target && !shape.multisampled;
        let seen = shape.color.filter(|_| drawn).map_or(Vec::new(), seen_as);
        let mut formats = vk::ImageFormatListCreateInfo::default().view_formats(&seen);
        let mut flags = vk::ImageCreateFlags::empty();
        if cube {
            flags |= vk::ImageCreateFlags::CUBE_COMPATIBLE;
        }
        if seen.len() > 1 {
            flags |= vk::ImageCreateFlags::MUTABLE_FORMAT;
        }
        let mut info = vk::ImageCreateInfo::default()
            .flags(flags)
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width: shape.width,
                height: shape.height,
                depth: 1,
            })
            .mip_levels(shape.levels)
            .array_layers(shape.layers)
            .samples(samples(shape.multisampled))
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(used | vk::ImageUsageFlags::SAMPLED);
        if seen.len() > 1 {
            // Told, they let the driver keep the colors compressed.
            info = info.push_next(&mut formats);
        }
        // SAFETY: the caller checked the size and the levels against the device's limits, and every device
        // can use the engine's formats so, those of several samples too, or was refused as it opened; those of blocks, where
        // `samples_blocks` says so, which the caller checked too.
        let raw = unsafe { self.raw.create_image(&info, None) }
            .map_err(|error| self.refused("creating an image", error))?;
        self.name(raw, label);
        let wanted = Wanted {
            // SAFETY: the image was just made.
            needs: unsafe { self.raw.get_image_memory_requirements(raw) },
            kind,
            purpose: Purpose::Gpu,
            alone: (kind == Kind::Target).then_some(raw),
        };
        let size = wanted.needs.size;
        let mut image = Image { raw, ..shape };
        let made = self.allocate(&wanted).and_then(|memory| {
            match self.view(&image, format, cube, &memory) {
                Ok(view) => Ok((view, memory)),
                Err(error) => {
                    self.free(memory);
                    Err(self.refused("giving an image its memory and its view", error))
                }
            }
        });
        let (view, memory) = made.inspect_err(|_| {
            // SAFETY: nothing used it.
            unsafe { self.raw.destroy_image(raw, None) };
        })?;
        self.name(view, label);
        image.view = view;
        self.submissions.follow(image);
        let object = Object::Image(image, memory);
        Ok((image, Held::new(self, object, size, Some(image))))
    }

    /// Gives `image` its `memory`, then makes the view by which it is drawn and read.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn view(
        &self,
        image: &Image,
        format: vk::Format,
        cube: bool,
        memory: &Allocation<Block>,
    ) -> Result<vk::ImageView, vk::Result> {
        // SAFETY: the memory is as the image asks, is its alone, and is given once.
        unsafe {
            self.raw
                .bind_image_memory(image.raw, memory.memory.memory, memory.offset)
        }?;
        let info = vk::ImageViewCreateInfo::default()
            .image(image.raw)
            .view_type(if cube {
                vk::ImageViewType::CUBE
            } else {
                vk::ImageViewType::TYPE_2D
            })
            .format(format)
            .subresource_range(image.whole());
        // SAFETY: the image has its memory, and one view of its own format, a cube's if it was made for one.
        unsafe { self.raw.create_image_view(&info, None) }
    }

    /// Makes the buffer of zeros, if there is none yet, which lives as long as the device.
    fn make_zeros(&self) -> Result<(), Failure> {
        if self.zeros.get().is_some() {
            return Ok(());
        }
        let usage = vk::BufferUsageFlags::TRANSFER_SRC;
        let (raw, memory) = self.make_buffer("zeros", ZEROS, usage, Purpose::Written)?;
        self.write_zeros(&memory, ZEROS);
        if let Err((raw, memory)) = self.zeros.set((raw, memory)) {
            // Another thread was faster.
            self.destroy_object(Object::Buffer(raw, memory));
        }
        Ok(())
    }

    /// Records the copy of `band` into `to` in `into`, outside of any pass.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn copy_band(
        &self,
        into: vk::CommandBuffer,
        from: vk::Buffer,
        band: &Band,
        to: &Image,
    ) {
        // SAFETY: `into` is being recorded, outside of a pass; the buffer holds the band, whose rows are
        // within the level; the texture is ready to be copied into, and both live until the submission ends.
        unsafe {
            self.raw.cmd_copy_buffer_to_image(
                into,
                from,
                to.raw,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[to.region(band)],
            );
        }
    }

    /// Fills `texture`, made ready to be copied into, with zeros, in `into`, outside of any pass.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn clear_texture(&self, into: vk::CommandBuffer, texture: &Image) {
        let format = texture.color();
        if !format.is_block_compressed() {
            // SAFETY: `into` is being recorded, outside of a pass; the texture is ready to be copied into,
            // is of colors, not of blocks, and lives until the submission ends.
            unsafe {
                self.raw.cmd_clear_color_image(
                    into,
                    texture.raw,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    &vk::ClearColorValue::default(),
                    &[texture.whole()],
                );
            }
            return;
        }
        // Vulkan clears no image of blocks: they are copied, all from the same zeros.
        let &(zeros, _) = self.zeros.get().expect("made with the first such texture");
        let size = (texture.width, texture.height);
        let rows = level_rows(format, size, texture.levels as usize);
        let (bands, _) = bands(&rows, texture.layers, ZEROS);
        let regions: Vec<_> = bands.iter().map(|band| texture.region(band)).collect();
        // SAFETY: as in `copy_band`; no band goes past the size at which they were cut, that of the buffer,
        // which lives as long as the device and which nothing writes any more.
        unsafe {
            self.raw.cmd_copy_buffer_to_image(
                into,
                zeros,
                texture.raw,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &regions,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The copies that fill a texture through buffers of `largest` bytes: for each, its level, its layer,
    /// where its data starts, the length of its rows in texels, and the rows and the size that it writes.
    type Copy = (u32, u32, u64, u32, (i32, u32, u32));

    fn copies(shape: Image, largest: u64) -> Vec<Copy> {
        let size = (shape.width, shape.height);
        let rows = level_rows(shape.color(), size, shape.levels as usize);
        let (bands, _) = bands(&rows, shape.layers, largest);
        let copy = |band| {
            let region = shape.region(band);
            let part = region.image_subresource;
            assert_eq!(part.layer_count, 1);
            assert_eq!(part.aspect_mask, vk::ImageAspectFlags::COLOR);
            let extent = region.image_extent;
            assert_eq!((region.image_offset.x, extent.depth), (0, 1));
            (
                part.mip_level,
                part.base_array_layer,
                region.buffer_offset,
                region.buffer_row_length,
                (region.image_offset.y, extent.width, extent.height),
            )
        };
        bands.iter().map(copy).collect()
    }

    #[test]
    fn each_face_of_a_cube_is_copied_to_its_layer() {
        let cube = Image {
            color: Some(TextureFormat::Rgba8Unorm),
            width: 2,
            height: 2,
            levels: 2,
            layers: FACES,
            ..Image::default()
        };
        let mut all = copies(cube, 1 << 20);
        all.sort_unstable_by_key(|&(level, layer, ..)| (level, layer));
        // Rows of 256 bytes, which are 64 texels.
        let parts: Vec<_> = (all.iter())
            .map(|&(level, layer, _, row, to)| (level, layer, row, to))
            .collect();
        let faces = |level, side| (0..FACES).map(move |face| (level, face, 64, (0, side, side)));
        assert_eq!(parts, faces(0, 2).chain(faces(1, 1)).collect::<Vec<_>>());
        let mut starts: Vec<_> = all.iter().map(|copy| copy.2).collect();
        starts.sort_unstable();
        starts.dedup();
        assert_eq!(starts.len(), 12, "each has data of its own");
    }

    #[test]
    fn blocks_end_where_their_level_ends() {
        let texture = Image {
            color: Some(TextureFormat::Bc7RgbaUnorm),
            width: 20,
            height: 12,
            levels: 5,
            layers: 1,
            ..Image::default()
        };
        // Blocks of 16 bytes: a row of 256 bytes is 16 of them, 64 texels. Two rows of blocks to a buffer.
        let all = copies(texture, 512);
        let parts: Vec<_> = (all.iter())
            .map(|&(level, _, _, row, to)| (level, row, to))
            .collect();
        assert_eq!(
            parts,
            [
                (0, 64, (0, 20, 8)),
                (0, 64, (8, 20, 4)),
                (1, 64, (0, 10, 6)),
                (2, 64, (0, 5, 3)),
                (3, 64, (0, 2, 1)),
                (4, 64, (0, 1, 1)),
            ]
        );
    }
}
