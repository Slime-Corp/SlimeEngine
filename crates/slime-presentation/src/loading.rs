//! What loading the world costs the player, measured and logged once it is over.

use std::time::{Duration, Instant};

/// The frames drawn while the world loads, and the longest interval between the starts of two
/// frames, until the first frame that draws the world whole has been followed by another.
#[derive(Default)]
pub(crate) struct Loading {
    /// How many frames were drawn without the whole world.
    frames: u64,
    /// When the last frame started.
    last: Option<Instant>,
    longest: Duration,
    /// When a frame first drew the world whole, since the start ([`slime_app::since_start`]), the
    /// player's control, as a game to control is measured
    /// (`docs/adr/0189-first-measures-of-time.md`); or since `restored`.
    shown: Option<Duration>,
    /// When a new GPU device replaced a lost one, for a world that loads again.
    restored: Option<Instant>,
}

impl Loading {
    /// The world loads again, with a new GPU device.
    pub(crate) fn again() -> Self {
        Self {
            restored: Some(Instant::now()),
            ..Self::default()
        }
    }

    /// Notes that a frame starts at `now`; whether the load is over, the interval that ends here
    /// holding the first frame that drew the world whole.
    pub(crate) fn frame_starts(&mut self, now: Instant) -> bool {
        if let Some(last) = self.last {
            self.longest = self.longest.max(now - last);
        }
        self.last = Some(now);
        self.is_shown()
    }

    /// Notes that a frame was drawn, the world `whole` or not.
    pub(crate) fn drew(&mut self, whole: bool) {
        if !whole {
            self.frames += 1;
        } else if self.shown.is_none() {
            self.shown = Some(
                self.restored
                    .map_or_else(slime_app::since_start, |at| at.elapsed()),
            );
        }
    }

    /// Whether a frame drew the world whole.
    pub(crate) fn is_shown(&self) -> bool {
        self.shown.is_some()
    }

    /// Logs when the world was first drawn whole, the frames drawn while it loaded, and the longest
    /// interval between two of them.
    pub(crate) fn log(&self) {
        let after = self.shown.unwrap_or_default().as_secs_f64() * 1e3;
        let since = if self.restored.is_some() {
            "the new GPU device"
        } else {
            "the start"
        };
        tracing::info!(
            frames = self.frames,
            longest_interval = ?self.longest,
            "the world is drawn whole, {after:.1} ms after {since}"
        );
    }
}
