//! The glyphs' atlas: textures that hold each glyph's image once, for every text that draws it.
//!
//! What is here knows no GPU, and is written once for every graphics interface: the glyph that each
//! page holds, and where, within what budget, which glyphs leave for others, and what must be written
//! into which region of which page. An interface makes the pages' textures when it is asked
//! ([`Atlas::make_pages`]), and gives them the changes that a draw reads before it reads them
//! ([`Atlas::take_changes`]). An interface whose queue writes at once does so directly, and minds the
//! draws that its host may not have submitted yet ([`GlyphTexels::taken_over`]); one that records its
//! writes in its host's frames goes through [`recorded`].

#[cfg(any(
    feature = "vulkan",
    all(feature = "d3d12", windows),
    all(feature = "metal", target_os = "macos")
))]
pub(crate) mod recorded;

use std::collections::{HashMap, HashSet};

use etagere::{AllocId, Allocation, AtlasAllocator, Size, size2};

use uwui::text::{Fonts, GlyphKey, GlyphPixels, GlyphRasterizer};

/// The side of an atlas page, in texels: a page of coverage takes 1 MiB, one of colors 4 MiB. A
/// glyph's image larger than a page, less the empty texel around it, is never drawn.
pub const ATLAS_PAGE_SIZE: u32 = 1024;

/// The memory that the atlas pages of a `UiRenderer` take at most by default, whatever interface
/// draws: 16 MiB, sixteen pages of coverage, some 50 000 glyphs of a text of 14 pixels.
pub const GLYPH_ATLAS_BUDGET: u64 = 16 << 20;

/// How many draws a glyph that draws nothing stays known without one asking for it.
const KEPT_WITHOUT_IMAGE: u64 = 256;

/// Where a glyph's image lies in the atlas, and how it is placed against its origin.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub(crate) page: usize,
    /// The image's top left texel in its page, inside the empty texel that borders it.
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// From the glyph's origin to the image's left edge, right positive, and to its top edge, up
    /// positive, in pixels.
    pub(crate) left: i32,
    pub(crate) top: i32,
    /// Whether the image is of colors, an emoji's, rather than of coverage.
    pub(crate) color: bool,
}

/// A page: the allocator that places images in it, and its texture, `T` on the graphics interface
/// that draws.
struct Page<T> {
    /// None from when a glyph asks for the page until [`Atlas::make_pages`], in the same draw.
    texture: Option<T>,
    allocator: AtlasAllocator,
    color: bool,
    /// Whether glyphs left it.
    left: bool,
    /// Its place among the pages and the glyphs that came.
    order: u64,
}

/// What the atlas knows of a glyph.
#[derive(Clone, Copy)]
enum Slot {
    /// Its image, in a page.
    Image(Place, AllocId),
    /// It draws nothing: a space, or a glyph that its face cannot draw.
    Nothing,
    /// Its image is larger than a page.
    Oversized,
}

/// A glyph that a draw asked for, and the draw that asked for it last.
struct Entry {
    slot: Slot,
    used: u64,
    /// Its place among the pages and the glyphs that came, which orders those that a draw last asked
    /// for together.
    order: u64,
}

/// What a page's texture must be given before a draw reads it, in the order in which it came.
pub(crate) enum Change {
    /// The page's texture is new and holds nothing: what its texels read as is not known, and no
    /// draw reads one that no [`Change::Glyph`] wrote.
    NewPage {
        page: usize,
        /// The page's own, which tells it from another of the same number.
        order: u64,
    },
    /// The image of a glyph is to be written.
    Glyph(GlyphTexels),
}

/// The image of a glyph, with the empty texel around it, as it is written into its page.
pub(crate) struct GlyphTexels {
    pub(crate) page: usize,
    /// The region's top left texel in the page.
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// The region's texels, row after row without padding: a byte each in a page of coverage; four in
    /// a page of colors, red, green, blue and alpha, the colors encoded as sRGB.
    pub(crate) texels: Vec<u8>,
    /// Whether its room may have been another glyph's, which a draw recorded before may still read:
    /// what an interface that writes at once, not in the order of what it records, looks at.
    #[cfg_attr(
        not(all(feature = "webgpu", target_family = "wasm")),
        expect(dead_code, reason = "WebGPU's path alone looks at it")
    )]
    pub(crate) taken_over: bool,
    key: GlyphKey,
    /// Its entry's, which tells it from the same glyph, gone and come again.
    order: u64,
}

/// What a draw did to the atlas.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Placed {
    pub(crate) rasterized: usize,
    pub(crate) left_out: usize,
}

/// The pages, their textures `T`, and the glyphs they hold, within a budget of memory.
pub(crate) struct Atlas<T> {
    /// The pages by their numbers; none where a page was let go, a number that the next page
    /// takes.
    pages: Vec<Option<Page<T>>>,
    glyphs: HashMap<GlyphKey, Entry>,
    /// What the draws so far changed, and that no interface took yet.
    changes: Vec<Change>,
    /// The textures of the pages let go, which no interface took back yet.
    let_go: Vec<T>,
    rasterizer: GlyphRasterizer,
    budget: u64,
    bytes: u64,
    /// The draw under way, which numbers each draw.
    draw: u64,
    /// The pages and the glyphs that came, which numbers each.
    count: u64,
    /// Of coverage and of colors, whether the draw under way found no more room for a new glyph.
    full: [bool; 2],
    /// The glyphs that the draw under way left out.
    left_out: HashSet<GlyphKey>,
    warned: bool,
}

impl<T> Atlas<T> {
    pub(crate) fn new(budget: u64) -> Self {
        Self {
            pages: Vec::new(),
            glyphs: HashMap::new(),
            changes: Vec::new(),
            let_go: Vec::new(),
            rasterizer: GlyphRasterizer::new(),
            budget,
            bytes: 0,
            draw: 0,
            count: 0,
            full: [false; 2],
            left_out: HashSet::new(),
            warned: false,
        }
    }

    /// Starts a draw: the glyphs that it asks for stay in the atlas until it ends. Now and then,
    /// it forgets the glyphs that draw nothing and that no draw asked for in a while.
    pub(crate) fn begin(&mut self) {
        self.draw += 1;
        self.full = [false; 2];
        self.left_out.clear();
        if self.draw.is_multiple_of(KEPT_WITHOUT_IMAGE) {
            let draw = self.draw;
            self.glyphs.retain(|_, entry| {
                matches!(entry.slot, Slot::Image(..)) || entry.used + KEPT_WITHOUT_IMAGE > draw
            });
        }
    }

    /// The memory that the pages take.
    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }

    /// How many page numbers there are, some of them let go.
    pub(crate) fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// The number of each page there is.
    pub(crate) fn pages(&self) -> impl Iterator<Item = usize> {
        (0..self.pages.len()).filter(|&index| self.pages[index].is_some())
    }

    /// The texture of the page `index`.
    ///
    /// # Panics
    ///
    /// If there is no such page, or [`Atlas::make_pages`] has not made its texture.
    pub(crate) fn texture(&self, index: usize) -> &T {
        let page = self.pages[index].as_ref().expect("a page there");
        page.texture.as_ref().expect("made before a draw reads it")
    }

    /// As [`Atlas::texture`], to put another in its place, which holds the same.
    #[cfg(all(feature = "webgpu", target_family = "wasm"))]
    pub(crate) fn texture_mut(&mut self, index: usize) -> &mut T {
        let page = self.pages[index].as_mut().expect("a page there");
        page.texture.as_mut().expect("made before a draw reads it")
    }

    /// Starts again without a page, once what its pages' textures held is lost.
    #[cfg(all(feature = "webgpu", target_family = "wasm"))]
    pub(crate) fn restart(&mut self) {
        *self = Self {
            warned: self.warned,
            ..Self::new(self.budget)
        };
    }

    /// Once a draw has [placed](Atlas::place) its glyphs, gives back to `let_go` the texture of each
    /// page that it let go, which draws recorded before may still read, then asks `make` for the
    /// texture of each page that it needs anew: [`ATLAS_PAGE_SIZE`] texels a side, of colors encoded
    /// as sRGB if it is given `true`, of coverage, one channel, otherwise.
    ///
    /// # Errors
    ///
    /// That of `make`. The pages without a texture are then let go, with their glyphs, so that the
    /// next draw asks again for what it needs alone.
    pub(crate) fn make_pages<E>(
        &mut self,
        let_go: impl FnMut(T),
        mut make: impl FnMut(bool) -> Result<T, E>,
    ) -> Result<(), E> {
        self.let_go.drain(..).for_each(let_go);
        for index in 0..self.pages.len() {
            if let Some(page) = &mut self.pages[index]
                && page.texture.is_none()
            {
                match make(page.color) {
                    Ok(texture) => page.texture = Some(texture),
                    Err(error) => {
                        self.let_go_of_unmade();
                        return Err(error);
                    }
                }
            }
        }
        Ok(())
    }

    /// What the pages' textures must be given, that this has not given yet, but for what has left the
    /// atlas since: the pages all have a texture ([`Atlas::make_pages`]).
    pub(crate) fn take_changes(&mut self) -> Vec<Change> {
        self.forget_changes_gone();
        std::mem::take(&mut self.changes)
    }

    /// Forgets the changes to what has left the atlas since.
    fn forget_changes_gone(&mut self) {
        let mut changes = std::mem::take(&mut self.changes);
        changes.retain(|change| self.holds(change));
        self.changes = changes;
    }

    /// Whether the page or the glyph of `change` is still in the atlas, in the same place: the room
    /// of one that left may be another's.
    pub(crate) fn holds(&self, change: &Change) -> bool {
        match change {
            &Change::NewPage { page, order } => {
                let page = self.pages.get(page).and_then(Option::as_ref);
                page.is_some_and(|page| page.order == order)
            }
            Change::Glyph(glyph) => {
                let entry = self.glyphs.get(&glyph.key);
                entry.is_some_and(|entry| entry.order == glyph.order)
            }
        }
    }

    /// Where the image of the glyph `key` lies: kept from an earlier draw, or rasterized with
    /// `fonts` and given to a page now, which its [change](Change) says. None for a glyph that draws
    /// nothing, or that no page has room for within the budget, the glyphs of this draw kept, or
    /// larger than a page.
    pub(crate) fn place(
        &mut self,
        fonts: &Fonts,
        key: GlyphKey,
        placed: &mut Placed,
    ) -> Option<Place> {
        if let Some(entry) = self.glyphs.get_mut(&key) {
            entry.used = self.draw;
            return match entry.slot {
                Slot::Image(place, _) => Some(place),
                Slot::Nothing => None,
                Slot::Oversized => {
                    placed.left_out += 1;
                    None
                }
            };
        }
        if self.left_out.contains(&key) {
            placed.left_out += 1;
            return None;
        }
        placed.rasterized += 1;
        let image = self
            .rasterizer
            .rasterize(fonts, key)
            .filter(|image| image.width > 0 && image.height > 0);
        let Some(image) = image else {
            self.remember(key, Slot::Nothing);
            return None;
        };
        let (pixels, color, texel) = match &image.pixels {
            GlyphPixels::Coverage(pixels) => (pixels, false, 1),
            GlyphPixels::Color(pixels) => (pixels, true, 4),
            // A kind of glyph's pixels that uwui gained and that this atlas does not keep yet.
            _ => return None,
        };
        // An empty texel around each image, so that filtering at its edge reads nothing of another.
        let (width, height) = (image.width + 2, image.height + 2);
        if width > ATLAS_PAGE_SIZE || height > ATLAS_PAGE_SIZE {
            self.remember(key, Slot::Oversized);
            self.leave_out(key, placed);
            return None;
        }
        let found = if self.full[usize::from(color)] {
            None
        } else {
            self.allocate(color, width, height)
        };
        let Some((page, id, x, y)) = found else {
            self.full[usize::from(color)] = true;
            self.leave_out(key, placed);
            return None;
        };
        let row = (width * texel) as usize;
        let mut padded = vec![0; row * height as usize];
        let glyph_row = (image.width * texel) as usize;
        for (index, source) in pixels.chunks_exact(glyph_row).enumerate() {
            let start = (index + 1) * row + texel as usize;
            padded[start..start + glyph_row].copy_from_slice(source);
        }
        let place = Place {
            page,
            x: x + 1,
            y: y + 1,
            width: image.width,
            height: image.height,
            left: image.left,
            top: image.top,
            color,
        };
        let order = self.remember(key, Slot::Image(place, id));
        self.changes.push(Change::Glyph(GlyphTexels {
            page,
            x,
            y,
            width,
            height,
            texels: padded,
            taken_over: self.pages[page].as_ref().is_some_and(|page| page.left),
            key,
            order,
        }));
        Some(place)
    }

    /// Keeps what it knows of the glyph `key`, and gives its place among those that came.
    fn remember(&mut self, key: GlyphKey, slot: Slot) -> u64 {
        self.count += 1;
        self.glyphs.insert(
            key,
            Entry {
                slot,
                used: self.draw,
                order: self.count,
            },
        );
        self.count
    }

    /// Counts `key` left out of this draw, and says so the first time.
    fn leave_out(&mut self, key: GlyphKey, placed: &mut Placed) {
        placed.left_out += 1;
        self.left_out.insert(key);
        if !self.warned {
            tracing::warn!(
                budget = self.budget,
                "glyphs that a draw asks for do not fit the atlas: they are left out (said once \
                 per renderer)"
            );
            self.warned = true;
        }
    }

    /// Room for an image of `width` × `height` texels in a page of colors or of coverage: in a
    /// page that has it; in a new page within the budget; freed by the glyphs of this kind that
    /// no draw asked for the longest; or in a new page, where pages whose glyphs this draw does
    /// not draw are let go, those that no draw asked for the longest first. Returns the page, the
    /// allocation and its top left texel.
    fn allocate(
        &mut self,
        color: bool,
        width: u32,
        height: u32,
    ) -> Option<(usize, AllocId, u32, u32)> {
        let size = size2(width as i32, height as i32);
        let found = |page: usize, allocation: Allocation| {
            let min = allocation.rectangle.min;
            Some((page, allocation.id, min.x as u32, min.y as u32))
        };
        for (index, page) in self.pages.iter_mut().enumerate() {
            if let Some(page) = page
                && page.color == color
                && let Some(allocation) = page.allocator.allocate(size)
            {
                return found(index, allocation);
            }
        }
        let page_bytes = page_bytes(color);
        if self.bytes + page_bytes <= self.budget {
            let (index, allocation) = self.start_page(color, size);
            return found(index, allocation);
        }
        // The glyphs of this kind that no draw asked for the longest leave first, until one page
        // has room.
        let mut unused: Vec<(u64, u64, GlyphKey)> = self
            .glyphs
            .iter()
            .filter_map(|(&key, entry)| match entry.slot {
                Slot::Image(place, _) if place.color == color && entry.used < self.draw => {
                    Some((entry.used, entry.order, key))
                }
                _ => None,
            })
            .collect();
        unused.sort_unstable_by_key(|&(used, order, _)| (used, order));
        for (_, _, key) in unused {
            let Some(Entry {
                slot: Slot::Image(place, id),
                ..
            }) = self.glyphs.remove(&key)
            else {
                unreachable!("listed above")
            };
            let page = self.pages[place.page].as_mut().expect("its glyph is in it");
            page.allocator.deallocate(id);
            page.left = true;
            if let Some(allocation) = page.allocator.allocate(size) {
                return found(place.page, allocation);
            }
        }
        // Pages, of either kind, whose glyphs this draw does not draw, let go until a page of this
        // kind fits the budget.
        let mut last_used: Vec<Option<u64>> = vec![Some(0); self.pages.len()];
        for (index, page) in self.pages.iter().enumerate() {
            if page.is_none() {
                last_used[index] = None;
            }
        }
        for entry in self.glyphs.values() {
            if let Slot::Image(place, _) = entry.slot
                && let Some(used) = &mut last_used[place.page]
            {
                *used = (*used).max(entry.used);
            }
        }
        let mut idle: Vec<(u64, usize)> = last_used
            .iter()
            .enumerate()
            .filter_map(|(index, used)| {
                used.filter(|&used| used < self.draw)
                    .map(|used| (used, index))
            })
            .collect();
        idle.sort_unstable();
        let freeable: u64 = idle
            .iter()
            .map(|&(_, index)| page_bytes_of(&self.pages[index]))
            .sum();
        if self.bytes - freeable + page_bytes > self.budget {
            return None;
        }
        for (_, index) in idle {
            if self.bytes + page_bytes <= self.budget {
                break;
            }
            self.let_go(index);
        }
        let (index, allocation) = self.start_page(color, size);
        found(index, allocation)
    }

    /// Adds a page of colors or of coverage, at the first number free, and places in it an image of
    /// `size` texels, no larger than a page: gives its number, and the image's room. Its texture is
    /// made by [`Atlas::make_pages`].
    fn start_page(&mut self, color: bool, size: Size) -> (usize, Allocation) {
        let side = ATLAS_PAGE_SIZE as i32;
        let mut allocator = AtlasAllocator::new(size2(side, side));
        let allocation = allocator
            .allocate(size)
            .expect("an empty page holds an image no larger than a page");
        self.count += 1;
        let page = Page {
            texture: None,
            allocator,
            color,
            left: false,
            order: self.count,
        };
        self.bytes += page_bytes(color);
        let index = match self.pages.iter().position(Option::is_none) {
            Some(index) => {
                self.pages[index] = Some(page);
                index
            }
            None => {
                self.pages.push(Some(page));
                self.pages.len() - 1
            }
        };
        self.changes.push(Change::NewPage {
            page: index,
            order: self.count,
        });
        (index, allocation)
    }

    /// Lets go of the pages that have no texture, and of what was to be written in them: a draw
    /// refused again and again keeps nothing more each time.
    fn let_go_of_unmade(&mut self) {
        for index in 0..self.pages.len() {
            if matches!(&self.pages[index], Some(page) if page.texture.is_none()) {
                self.let_go(index);
            }
        }
        self.forget_changes_gone();
    }

    /// Lets go of the page `index` and of the glyphs it holds.
    fn let_go(&mut self, index: usize) {
        let page = self.pages[index].take().expect("a page there");
        self.bytes -= page_bytes(page.color);
        self.let_go.extend(page.texture);
        self.glyphs.retain(|_, entry| match entry.slot {
            Slot::Image(place, _) => place.page != index,
            _ => true,
        });
    }
}

/// The memory that a page of colors or of coverage takes.
fn page_bytes(color: bool) -> u64 {
    let texel = if color { 4 } else { 1 };
    u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE * texel)
}

/// The memory that a page takes; none where it was let go.
fn page_bytes_of<T>(page: &Option<Page<T>>) -> u64 {
    page.as_ref().map_or(0, |page| page_bytes(page.color))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use uwui::text::{TextBounds, TextStyle};

    use super::*;

    /// A glyph, the size of its image, an empty texel around it, and that image's texels.
    pub(super) type Glyph = (GlyphKey, [u32; 2], Vec<u8>);

    /// Letters of which some twenty fill a page of coverage.
    pub(super) fn letters(fonts: &mut Fonts) -> Vec<Glyph> {
        let text = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
        glyphs(fonts, "NotoSans.ttf", "Noto Sans", text)
    }

    /// The glyphs of `text`, large, of uwui's font `file`, of the family `family`.
    pub(super) fn glyphs(fonts: &mut Fonts, file: &str, family: &str, text: &str) -> Vec<Glyph> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../uwui/tests/fonts");
        let font = std::fs::read(folder.join(file)).expect("the font is there");
        fonts.register(font).expect("a font");
        let style = TextStyle {
            fonts: vec![family.to_owned()],
            size: 250.0,
            ..TextStyle::default()
        };
        let layout = fonts.lay_out(text, &style, 1.0, TextBounds::default());
        let mut rasterizer = GlyphRasterizer::new();
        let keys = layout.runs().iter().flat_map(|run| run.placed());
        keys.filter_map(|glyph| {
            // The font is a part of its family's, without some of the glyphs.
            let image = rasterizer.rasterize(fonts, glyph.key)?;
            let (pixels, texel) = match &image.pixels {
                GlyphPixels::Coverage(pixels) => (pixels, 1),
                GlyphPixels::Color(pixels) => (pixels, 4),
                _ => panic!("a glyph of coverage or of colors"),
            };
            let (width, height) = (image.width + 2, image.height + 2);
            let mut padded = vec![0; (width * height) as usize * texel];
            for (at, bytes) in pixels.chunks_exact(texel).enumerate() {
                let (x, y) = (at as u32 % image.width, at as u32 / image.width);
                let start = ((y + 1) * width + x + 1) as usize * texel;
                padded[start..start + texel].copy_from_slice(bytes);
            }
            Some((glyph.key, [width, height], padded))
        })
        .collect()
    }

    /// A page that the GPU does not hold fails the draw that needs it, not those after, which ask for
    /// one only if they need it too.
    #[test]
    fn a_page_refused_is_asked_for_again_by_a_draw_that_needs_it_alone() {
        let mut fonts = Fonts::new();
        let (letter, ..) = letters(&mut fonts)[0];
        let mut atlas = Atlas::<()>::new(GLYPH_ATLAS_BUDGET);
        let mut draw = |letter: Option<GlyphKey>, makes: bool| {
            atlas.begin();
            let mut placed = Placed::default();
            let place = letter.and_then(|letter| atlas.place(&fonts, letter, &mut placed));
            assert_eq!(place.is_some(), letter.is_some());
            let mut asked = 0;
            let made = atlas.make_pages(
                |()| panic!("a page that no draw read"),
                |_| {
                    asked += 1;
                    if makes { Ok(()) } else { Err("refused") }
                },
            );
            let changes = atlas.changes.len();
            (
                made.is_ok(),
                asked,
                placed.rasterized,
                atlas.bytes(),
                changes,
            )
        };
        let page = page_bytes(false);
        // Refused twice: nothing of the glyph is kept to be written.
        assert_eq!(draw(Some(letter), false), (false, 1, 1, 0, 0));
        assert_eq!(draw(Some(letter), false), (false, 1, 1, 0, 0));
        assert_eq!(draw(None, false), (true, 0, 0, 0, 0));
        // The page and the glyph, which nothing takes here.
        assert_eq!(draw(Some(letter), true), (true, 1, 1, page, 2));
        assert_eq!(draw(Some(letter), false), (true, 0, 0, page, 2));
    }
}
