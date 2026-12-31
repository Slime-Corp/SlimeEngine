//! What the CPU writes into buffers and textures: copies that wait for the next submission.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use super::Handles;
use super::states::{Access, Barrier, Opening, States, Use};
use crate::texture::Band;

/// A copy from a buffer that the CPU wrote.
#[derive(Debug)]
pub(crate) enum Copied<H: Handles> {
    /// `size` bytes from byte `start` of `from`, into `to` from byte `offset`.
    Range {
        from: H::Buffer,
        start: u64,
        to: H::Buffer,
        offset: u64,
        size: u64,
    },
    /// Rows of a texture. Two bands never hold the same texels: nothing writes a texture twice.
    #[cfg_attr(not(test), expect(dead_code, reason = "textures come with N6"))]
    Band {
        from: H::Buffer,
        band: Band,
        to: H::Image,
    },
}

/// Something just created, to fill with zeros, since the writes that follow leave a part of it, or
/// come in a later submission.
#[derive(Debug)]
pub(crate) enum Blank<H: Handles> {
    Buffer(H::Buffer),
    #[cfg_attr(not(test), expect(dead_code, reason = "textures come with N6"))]
    Texture(H::Image),
}

/// What a submission records before its own passes, in this order.
#[derive(Debug)]
pub(crate) enum Command<H: Handles> {
    /// Barriers of images, and one of all buffers at once, from an access to another.
    Barrier {
        images: Vec<Barrier<H::Image>>,
        buffers: Option<(Access, Access)>,
    },
    /// Fills a whole buffer with zeros.
    ZeroBuffer(H::Buffer),
    /// Fills a whole image with zeros: a texture by a copy, [`Access::CopiedInto`], a target as a pass
    /// that clears it, [`Access::Drawn`].
    ZeroImage(H::Image, Access),
    Copy(Copied<H>),
}

/// The writes that wait for the next submission.
///
/// No pass writes a buffer nor a texture, so that between two submissions each is ready to be read:
/// one barrier before the writes, and one after, are all that they need. That is why a pass declares
/// neither.
#[derive(Debug)]
pub(crate) struct Writes<H: Handles> {
    blanks: Vec<Blank<H>>,
    /// The copies, and a barrier before each that writes again what one since the last barrier wrote:
    /// the GPU runs the others in any order.
    copies: Vec<Command<H>>,
    /// Each texture that they write.
    textures: Vec<H::Image>,
    /// Whether they write a buffer.
    buffers: bool,
    /// The bytes written in each buffer since the last barrier: the start of each range, and its end.
    unordered: HashMap<H::Buffer, BTreeMap<u64, u64>>,
}

impl<H: Handles> Default for Writes<H> {
    fn default() -> Self {
        Self {
            blanks: Vec::new(),
            copies: Vec::new(),
            textures: Vec::new(),
            buffers: false,
            unordered: HashMap::new(),
        }
    }
}

impl<H: Handles> Writes<H> {
    /// Adds zeros. They come before every copy: what they fill was just created.
    pub(crate) fn zero(&mut self, blank: Blank<H>) {
        match blank {
            Blank::Buffer(_) => self.buffers = true,
            Blank::Texture(texture) => self.write_texture(texture),
        }
        self.blanks.push(blank);
    }

    /// Adds a copy, after all those there.
    pub(crate) fn copy(&mut self, copied: Copied<H>) {
        match copied {
            Copied::Range {
                to, offset, size, ..
            } => {
                debug_assert!(size > 0, "Vulkan refuses a copy of nothing");
                self.buffers = true;
                self.order(to, offset..offset + size);
            }
            Copied::Band { to, .. } => self.write_texture(to),
        }
        self.copies.push(Command::Copy(copied));
    }

    fn write_texture(&mut self, texture: H::Image) {
        // From the end: the bands of a texture come together.
        if !self.textures.iter().rev().any(|&known| known == texture) {
            self.textures.push(texture);
        }
    }

    /// Adds a barrier if something since the last one wrote a byte of `range` of `buffer`.
    fn order(&mut self, buffer: H::Buffer, range: Range<u64>) {
        let written = self.unordered.entry(buffer).or_default();
        // The ranges are apart: of those that start before its end, the last reaches the furthest.
        let before = written.range_mut(..range.end).next_back();
        match before {
            Some((_, end)) if *end > range.start => {
                self.copies.push(Command::Barrier {
                    images: Vec::new(),
                    buffers: Some((Access::CopiedInto, Access::CopiedInto)),
                });
                self.unordered.clear();
                let written = BTreeMap::from([(range.start, range.end)]);
                self.unordered.insert(buffer, written);
            }
            // One write after another, as a mesh's into a shared buffer, stay one range.
            Some((_, end)) if *end == range.start => *end = range.end,
            _ => {
                written.insert(range.start, range.end);
            }
        }
    }

    /// Whether they write the texture `image`.
    pub(crate) fn writes_texture(&self, image: H::Image) -> bool {
        self.textures.contains(&image)
    }

    /// Records, for the next submission, the writes, then what the images of its recording need,
    /// `opening`.
    pub(crate) fn before(
        self,
        opening: Opening<H::Image>,
        states: &mut States<H::Image>,
    ) -> Vec<Command<H>> {
        let mut take = |textures: &[H::Image], access| -> Vec<Barrier<H::Image>> {
            let used = textures.iter().map(|&image| Use {
                image,
                access,
                replaces: false,
            });
            used.filter_map(|used| states.change(used)).collect()
        };
        let buffers = |before, after| self.buffers.then_some((before, after));
        let zeroed: Vec<H::Image> = (self.blanks.iter())
            .filter_map(|blank| match *blank {
                Blank::Buffer(_) => None,
                Blank::Texture(texture) => Some(texture),
            })
            .collect();

        let mut commands = Vec::new();
        commands.extend(barrier(
            take(&self.textures, Access::CopiedInto),
            buffers(Access::Read, Access::CopiedInto),
        ));
        commands.extend(self.blanks.iter().map(|blank| match *blank {
            Blank::Buffer(buffer) => Command::ZeroBuffer(buffer),
            Blank::Texture(texture) => Command::ZeroImage(texture, Access::CopiedInto),
        }));
        if !self.blanks.is_empty() && !self.copies.is_empty() {
            commands.extend(barrier(
                take(&zeroed, Access::CopiedInto),
                buffers(Access::CopiedInto, Access::CopiedInto),
            ));
        }
        commands.extend(self.copies);
        // The textures are ready to be read, and the targets for the first use of the recording.
        let mut images = take(&self.textures, Access::Read);
        images.extend(opening.barriers);
        commands.extend(barrier(images, buffers(Access::CopiedInto, Access::Read)));
        let targets = opening.zeroed.into_iter();
        commands.extend(targets.map(|target| Command::ZeroImage(target, Access::Drawn)));
        commands.extend(barrier(opening.after_zeros, None));
        commands
    }
}

/// The barriers of a command, unless there are none.
fn barrier<H: Handles>(
    images: Vec<Barrier<H::Image>>,
    buffers: Option<(Access, Access)>,
) -> Option<Command<H>> {
    (!images.is_empty() || buffers.is_some()).then_some(Command::Barrier { images, buffers })
}
