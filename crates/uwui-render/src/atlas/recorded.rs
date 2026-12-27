//! An atlas on an interface that records its textures' changes in the frames of its host: what each
//! frame records, and how long a texture lives, the rules that such interfaces share, whatever they
//! record.
//!
//! A frame recorded may never be submitted, while others, recorded before its host said so, read
//! what it was to write. So no frame counts on one before it: each records again every change that
//! no finished frame is known to have made, and a change is forgotten once a frame that recorded it
//! is finished. A glyph's image is thus copied once for each frame in flight when it comes, and
//! never after.
//!
//! The texture of a page let go is kept until no frame in flight may read it: the draws that do are of
//! frames up to the one that let go of it.

use super::{Atlas, Change};
use crate::canvas::CanvasStats;
use crate::canvas::slots::{Hold, Slots};
use crate::error::Error;

/// An atlas whose textures `T` the frames of a host write and read. Each draw asks it, in this order, for
/// [places](Atlas::place), for the [pages](InFrames::prepare), for what it is to
/// [record](InFrames::lacking), then says that it is [recorded](InFrames::drawn).
pub(crate) struct InFrames<T> {
    pub(crate) atlas: Atlas<T>,
    /// The atlas's changes that no finished frame is known to have made.
    changes: Recorded,
    /// The textures of the pages let go, each with the frame whose draw let go of it: no later one
    /// reads it.
    let_go: Vec<(u64, T)>,
}

impl<T> InFrames<T> {
    /// An atlas of `budget` bytes at most.
    pub(crate) fn new(budget: u64) -> Self {
        Self {
            atlas: Atlas::new(budget),
            changes: Recorded::new(),
            let_go: Vec::new(),
        }
    }

    /// Makes, by `make` as [`Atlas::make_pages`] asks it, the pages that a draw of the frame `frame` has
    /// placed its glyphs in, and drops the textures let go that no draw of `slots` may read anymore,
    /// `finished` being the last frame that the GPU has finished. The atlas keeps every other texture,
    /// so that those which this draw reads live until its frame is finished or abandoned.
    ///
    /// # Errors
    ///
    /// Those of `make`: the draw then ends there, and records nothing.
    pub(crate) fn prepare<Held: Hold>(
        &mut self,
        slots: &Slots<Held>,
        frame: u64,
        finished: u64,
        make: impl FnMut(bool) -> Result<T, Error>,
    ) -> Result<(), Error> {
        let Self {
            atlas,
            changes,
            let_go,
        } = self;
        let_go.retain(|(frame, _)| slots.read_up_to(*frame, finished));
        atlas.make_pages(|page| let_go.push((frame, page)), make)?;
        changes.take(atlas, finished);
        Ok(())
    }

    /// The changes that a draw of the frame `frame` records ([`Recorded::lacking`]).
    pub(crate) fn lacking(&self, frame: u64) -> impl Iterator<Item = &Change> {
        self.changes.lacking(frame)
    }

    /// Says that a draw of the frame `frame` is recorded, whose `stats` these are: one that draws nothing
    /// recorded nothing, and leaves the changes to the next.
    pub(crate) fn drawn(&mut self, frame: u64, stats: &CanvasStats) {
        if stats.passes > 0 {
            self.changes.record(frame);
        }
    }

    /// Says that the frame `frame` is never submitted ([`Recorded::abandon`]).
    pub(crate) fn abandon(&mut self, frame: u64) {
        self.changes.abandon(frame);
    }
}

/// The changes that no finished frame is known to have made.
pub(crate) struct Recorded {
    /// Each with the first frame that recorded it, since when every frame that recorded anything did:
    /// none for one that no frame did yet, or whose first frame was abandoned.
    ///
    /// A page's own change comes before those of its glyphs, and its frame is never a later one, so
    /// that a frame which starts a page anew also writes all that the page holds.
    changes: Vec<(Option<u64>, Change)>,
    /// The last frame that recorded them.
    last: Option<u64>,
}

impl Recorded {
    pub(crate) fn new() -> Self {
        Self {
            changes: Vec::new(),
            last: None,
        }
    }

    /// Takes the changes that `atlas` gives, and forgets those that a frame up to `finished`, the
    /// last one that the GPU has finished, made, and those of what has left the atlas: their room
    /// may be another's.
    pub(crate) fn take<T>(&mut self, atlas: &mut Atlas<T>, finished: u64) {
        self.changes.retain(|(first, change)| {
            first.is_none_or(|first| first > finished) && atlas.holds(change)
        });
        let new = atlas.take_changes().into_iter();
        self.changes.extend(new.map(|change| (None, change)));
    }

    /// The changes that a draw of the frame `frame` records before it reads the atlas, in their
    /// order: all of them, but for those that an earlier draw of the frame recorded. No two write
    /// one texel.
    pub(crate) fn lacking(&self, frame: u64) -> impl Iterator<Item = &Change> {
        let recorded = self.last == Some(frame);
        self.changes
            .iter()
            .filter(move |(first, _)| first.is_none() || !recorded)
            .map(|(_, change)| change)
    }

    /// Says that a draw of the frame `frame` recorded what that frame [lacked](Recorded::lacking).
    pub(crate) fn record(&mut self, frame: u64) {
        for (first, _) in &mut self.changes {
            first.get_or_insert(frame);
        }
        self.last = Some(frame);
    }

    /// Says that the frame `frame` is never submitted. What it recorded first is recorded again, and
    /// so is all that came after, in the pages that it was to start. Its number is never a later
    /// frame's, as the contract of the draws asks: that frame would pass for one that recorded.
    pub(crate) fn abandon(&mut self, frame: u64) {
        for (first, _) in &mut self.changes {
            first.take_if(|first| *first >= frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::ops::Range;
    use std::rc::{Rc, Weak};
    use std::time::Duration;

    use uwui::text::Fonts;

    use super::*;
    use crate::atlas::tests::{glyphs, letters};
    use crate::atlas::{ATLAS_PAGE_SIZE, GlyphTexels, Placed};

    /// A slot of a draw, which holds nothing.
    struct Held;

    impl Hold for Held {
        type Kept = ();

        fn size(&self) -> u64 {
            0
        }

        fn time(&self) -> Result<Option<Duration>, Error> {
            Ok(None)
        }
    }

    /// An image of a GPU that runs its commands as they are submitted: the bytes of its texels,
    /// `UNKNOWN` where nothing wrote since the image was made or forgotten, none at all for an image
    /// that no command ever put in a layout.
    struct Image {
        color: bool,
        bytes: RefCell<Vec<u8>>,
    }

    /// No glyph is of this byte alone, and the texels around each are 0.
    const UNKNOWN: u8 = 0x5A;

    /// A region of an image: its top left texel, its size, and its texels' bytes, row after row.
    struct Region {
        image: Weak<Image>,
        corner: [u32; 2],
        size: [u32; 2],
        bytes: Vec<u8>,
    }

    /// What a frame records, in its order. It keeps no image: its atlas does.
    enum Command {
        /// The image holds nothing that is known from there on.
        Forget(Weak<Image>),
        Write(Region),
        /// A draw reads the region, which must hold those bytes.
        Read(Region),
    }

    /// The image that a command names, which nothing may have destroyed before the GPU runs it.
    fn alive(image: &Weak<Image>) -> Rc<Image> {
        image.upgrade().expect("destroyed before a frame reads it")
    }

    fn run(commands: Vec<Command>) {
        for command in commands {
            match command {
                Command::Forget(image) => {
                    let image = alive(&image);
                    let texel = if image.color { 4 } else { 1 };
                    let length = (ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE) as usize * texel;
                    image.bytes.replace(vec![UNKNOWN; length]);
                }
                Command::Write(region) => {
                    let image = alive(&region.image);
                    for (row, bytes) in rows(&region) {
                        image.bytes.borrow_mut()[row].copy_from_slice(bytes);
                    }
                }
                Command::Read(region) => {
                    let image = alive(&region.image);
                    for (row, bytes) in rows(&region) {
                        assert!(image.bytes.borrow()[row] == *bytes, "read by a draw");
                    }
                }
            }
        }
    }

    /// Each row of a region: its bytes in its image, and what they are.
    fn rows(region: &Region) -> impl Iterator<Item = (Range<usize>, &[u8])> {
        let ([x, y], [width, height]) = (region.corner, region.size);
        let texel = region.bytes.len() / (width * height) as usize;
        let rows = region.bytes.chunks_exact(width as usize * texel);
        rows.zip(y..).map(move |(bytes, y)| {
            let start = (y * ATLAS_PAGE_SIZE + x) as usize * texel;
            (start..start + bytes.len(), bytes)
        })
    }

    /// Frames of draws that ask for glyphs by chance, submitted at once or several later, dropped, the
    /// renderer hearing of it at once or once others are recorded; finished one by one or not for long;
    /// and a page refused now and then, a draw refused, or one that draws nothing. The atlas has room for
    /// one page of coverage, which holds a part of the glyphs, so that they take the room of others, or
    /// for one of colors, so that pages are let go too. Whatever comes, each draw of each frame submitted
    /// reads its own glyphs, from textures that live until the GPU is known to have finished them; and the
    /// next draw after that drops those of the pages let go.
    #[test]
    fn each_frame_submitted_reads_its_own_glyphs_whichever_are_dropped() {
        let mut fonts = Fonts::new();
        let letters = letters(&mut fonts);
        // They go into a page of colors.
        let emoji = "\u{2705}\u{1F7E2}\u{1F4BB}";
        let emoji = glyphs(&mut fonts, "NotoColorEmoji.ttf", "Noto Color Emoji", emoji);
        let page = u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE);
        let (mut reads, mut writes, mut let_go) = (0, 0, 0);
        for seed in 1..=60u64 {
            // Numbers by chance, the same at each run (xorshift64).
            let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut chance = |among: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 32) % among
            };
            let colors = seed % 8 == 0;
            let mut atlas = InFrames::new(if colors { 4 * page } else { page });
            let mut slots = Slots::new();
            // Every image made; for each draw recorded, its frame and what it reads or writes, until the
            // renderer is told that the frame is finished or dropped.
            let mut made: Vec<Weak<Image>> = Vec::new();
            let mut in_flight: Vec<(u64, Vec<Weak<Image>>)> = Vec::new();
            // The images of the atlas's pages after its last draw, and those that it let go of before,
            // each with the frame whose draw did.
            let mut pages: Vec<Weak<Image>> = Vec::new();
            let mut gone: Vec<(u64, Weak<Image>)> = Vec::new();
            // The frames recorded that the host still holds; those that it dropped, and has not said;
            // the last one submitted, and the last one that the renderer is told is finished.
            let (mut held, mut dropped) = (Vec::new(), Vec::new());
            let (mut submitted, mut finished) = (0, 0);
            for frame in 1..=60u64 {
                let mut commands = Vec::new();
                // Three draws at most, none where the host draws something else alone.
                for _ in 0..chance(4) {
                    atlas.atlas.begin();
                    let glyphs = if colors && chance(2) == 0 {
                        &emoji
                    } else {
                        &letters
                    };
                    let mut asked = Vec::new();
                    for _ in 0..chance(9) {
                        let (key, size, bytes) = &glyphs[chance(glyphs.len() as u64) as usize];
                        let place = atlas.atlas.place(&fonts, *key, &mut Placed::default());
                        asked.extend(place.map(|place| (place, *size, bytes)));
                    }
                    let refused = chance(8) == 0;
                    let prepared = atlas.prepare(&slots, frame, finished, |color| {
                        if refused {
                            return Err(Error::DeviceLost);
                        }
                        let image = Rc::new(Image {
                            color,
                            bytes: RefCell::default(),
                        });
                        made.push(Rc::downgrade(&image));
                        Ok(image)
                    });
                    let lives = |image: &Weak<Image>| image.strong_count() > 0;
                    assert!(
                        in_flight.iter().all(|(_, used)| used.iter().all(lives)),
                        "destroyed while a frame in flight may read it"
                    );
                    gone.retain(|(_, image)| lives(image));
                    assert!(
                        gone.iter()
                            .all(|(last, _)| in_flight.iter().any(|(of, _)| of <= last)),
                        "kept while no frame in flight may read it"
                    );
                    let before = std::mem::take(&mut pages);
                    let textures = atlas.atlas.pages().map(|page| atlas.atlas.texture(page));
                    pages.extend(textures.map(Rc::downgrade));
                    let left = before
                        .into_iter()
                        .filter(|image| !pages.iter().any(|page| page.ptr_eq(image)));
                    gone.extend(left.map(|image| (frame, image)));
                    if prepared.is_err() {
                        continue;
                    }
                    slots.finish(finished).expect("finished");
                    match chance(16) {
                        // The draw is refused.
                        0 => continue,
                        // It has nothing to draw, and records nothing.
                        1 => {
                            atlas.drawn(frame, &CanvasStats::default());
                            continue;
                        }
                        _ => {}
                    }
                    let mut used = Vec::new();
                    let mut written: Vec<(usize, [u32; 2], [u32; 2])> = Vec::new();
                    for change in atlas.lacking(frame) {
                        let (&Change::NewPage { page, .. }
                        | &Change::Glyph(GlyphTexels { page, .. })) = change;
                        let image = Rc::downgrade(atlas.atlas.texture(page));
                        used.push(image.clone());
                        commands.push(match change {
                            Change::NewPage { .. } => Command::Forget(image),
                            Change::Glyph(glyph) => {
                                let start = [glyph.x, glyph.y];
                                let end = [glyph.x + glyph.width, glyph.y + glyph.height];
                                let apart = |&(of, from, to): &(usize, [u32; 2], [u32; 2])| {
                                    of != page
                                        || (0..2).any(|axis| {
                                            end[axis] <= from[axis] || to[axis] <= start[axis]
                                        })
                                };
                                assert!(written.iter().all(apart), "a texel written twice");
                                written.push((page, start, end));
                                writes += 1;
                                Command::Write(Region {
                                    image,
                                    corner: start,
                                    size: [glyph.width, glyph.height],
                                    bytes: glyph.texels.clone(),
                                })
                            }
                        });
                    }
                    let slot = slots.free(0, |_| Ok(()), || Ok(Held)).expect("a slot");
                    slot.take(frame, ());
                    let one_pass = CanvasStats {
                        passes: 1,
                        ..CanvasStats::default()
                    };
                    atlas.drawn(frame, &one_pass);
                    reads += asked.len();
                    for (place, size, bytes) in asked {
                        let image = Rc::downgrade(atlas.atlas.texture(place.page));
                        used.push(image.clone());
                        commands.push(Command::Read(Region {
                            image,
                            corner: [place.x - 1, place.y - 1],
                            size,
                            bytes: bytes.clone(),
                        }));
                    }
                    in_flight.push((frame, used));
                }
                held.push((frame, commands));
                // What the host does of the frames that it holds, the oldest first.
                while held.len() > 3 || (!held.is_empty() && chance(2) == 0) {
                    let (frame, commands) = held.remove(0);
                    if chance(4) == 0 {
                        dropped.push(frame);
                    } else {
                        run(commands);
                        submitted = frame;
                    }
                }
                // It says what it dropped before it says that a later frame is finished.
                let said = chance(3) == 0;
                if said {
                    for frame in dropped.drain(..) {
                        slots.abandon(frame);
                        atlas.abandon(frame);
                        in_flight.retain(|(of, _)| *of != frame);
                    }
                }
                if dropped.is_empty() && chance(2) == 0 {
                    finished = submitted;
                    in_flight.retain(|(of, _)| *of > finished);
                }
            }
            // Once every frame is finished or dropped, the next draw keeps the atlas's own pages alone.
            for frame in held.into_iter().map(|(frame, _)| frame).chain(dropped) {
                slots.abandon(frame);
                atlas.abandon(frame);
            }
            atlas.atlas.begin();
            atlas
                .prepare(&slots, 61, submitted, |_| {
                    panic!("no glyph asks for a page")
                })
                .expect("prepared");
            let alive = made.iter().filter(|image| image.strong_count() > 0);
            assert_eq!(alive.count(), atlas.atlas.pages().count());
            let_go += made.len() - atlas.atlas.pages().count();
        }
        assert!(
            reads > 10_000 && writes > 10_000 && let_go > 100,
            "{reads} read, {writes} written, {let_go} let go"
        );
    }

    /// Once a frame that made them is finished, no change is recorded again.
    #[test]
    fn a_change_is_forgotten_once_a_frame_that_made_it_is_finished() {
        let mut fonts = Fonts::new();
        let glyphs = letters(&mut fonts);
        let mut atlas = Atlas::new(u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE));
        let mut recorded = Recorded::new();
        // The frames 1 and 2 record all, the first is dropped, and the third records all once more.
        for (frame, finished, lacking) in [(1, 0, 2), (2, 0, 2), (3, 0, 2), (4, 2, 2), (5, 3, 0)] {
            atlas.begin();
            let place = atlas.place(&fonts, glyphs[0].0, &mut Placed::default());
            assert!(place.is_some());
            atlas
                .make_pages(|()| {}, |_| Ok::<_, Error>(()))
                .expect("made");
            recorded.take(&mut atlas, finished);
            // The page and its glyph.
            assert_eq!(recorded.lacking(frame).count(), lacking, "frame {frame}");
            recorded.record(frame);
            assert_eq!(
                recorded.lacking(frame).count(),
                0,
                "a second draw of {frame}"
            );
            if frame == 2 {
                recorded.abandon(1);
            }
        }
    }
}
