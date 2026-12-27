//! When a swap chain's images showed, from DXGI's statistics
//! (`docs/adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md`):
//! part of the host's core, which calls no platform, each reading given to it by `crate::gpu`, so
//! that it is tested on every platform.
//!
//! DXGI numbers a swap chain's presents, and tells of the last image shown its present's number and
//! the refresh that showed it, counted; and of the refresh last timed, its count and its time. The
//! two refreshes are often the same one; where they part, the image's time lies on the line that
//! two refreshes timed draw. An image that a later one follows between two readings is not told.
//!
//! Two refreshes timed tell the display's period too, whatever the frames' own rate.
//!
//! What cannot be true is not told either: a time of zero, which Windows Server 2025 gives on a
//! display without a graphics card; an image shown before its present ended; two refreshes timed
//! that no display's period parts.

use std::collections::VecDeque;
use std::time::Duration;

use uwui::time::Instant;

/// The shortest and the longest gap between two refreshes, or two signals of them, that counts as a
/// period: shorter, two signals of one refresh; longer, a window that the compositor signals rarely,
/// as niri a hidden one, once a second.
pub(crate) const GAP_RANGE: (Duration, Duration) =
    (Duration::from_micros(500), Duration::from_millis(250));

/// How many presents wait for their image's time at most: the oldest is let go of past it.
const WAITING: usize = 16;

/// What DXGI tells at once (`DXGI_FRAME_STATISTICS`), its time on the host's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Reading {
    /// The number of the last present whose image showed.
    pub(crate) present: u32,
    /// The refresh that showed it, counted.
    pub(crate) refresh: u32,
    /// The refresh last timed: its count, and its time.
    pub(crate) timed: (u32, Instant),
}

/// An image that the statistics tell shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Told {
    /// The host's number of the image.
    pub(crate) image: u64,
    /// When it showed.
    pub(crate) shown: Instant,
    /// The display's period, once two refreshes were timed.
    pub(crate) period: Option<Duration>,
}

/// The presents of one swap chain whose images' times are awaited: a swap chain made again starts
/// another, its presents numbered anew.
#[derive(Debug, Default)]
pub(crate) struct Statistics {
    /// The presents not told yet, oldest first.
    waiting: VecDeque<Present>,
    /// The last two refreshes timed, of different counts, the older first.
    timed: Option<(u32, Instant)>,
    before: Option<(u32, Instant)>,
}

/// A present whose image's time is awaited.
#[derive(Clone, Copy, Debug)]
struct Present {
    /// Its number, as DXGI counts them.
    number: u32,
    /// The host's number of its image.
    image: u64,
    /// When it ended.
    ended: Instant,
}

impl Statistics {
    /// The host presented the image that it numbers `image`, DXGI's present numbered `number`, which
    /// ended at `ended`.
    pub(crate) fn presented(&mut self, number: u32, image: u64, ended: Instant) {
        if self.waiting.len() == WAITING {
            self.waiting.pop_front();
        }
        self.waiting.push_back(Present {
            number,
            image,
            ended,
        });
    }

    /// The refreshes' counts start anew, as at a change of the display's mode: no line is drawn from
    /// a refresh timed before to one timed after.
    pub(crate) fn disjoint(&mut self) {
        (self.timed, self.before) = (None, None);
    }

    /// The image that `reading` tells shown; none where it was told already, or where its time is
    /// not known. The presents before it are let go of.
    pub(crate) fn told(&mut self, reading: Reading) -> Option<Told> {
        if reading.timed.1 == Instant::from_nanos(0) {
            return None;
        }
        if self.timed.is_none_or(|timed| timed.0 != reading.timed.0) {
            self.before = self.timed.replace(reading.timed);
        }
        let at = self
            .waiting
            .iter()
            .position(|present| present.number == reading.present)?;
        let present = self.waiting.drain(..=at).next_back()?;
        let shown = self.time_of(reading.refresh)?;
        (shown >= present.ended).then(|| Told {
            image: present.image,
            shown,
            period: self.period(),
        })
    }

    /// The display's period, from the last two refreshes timed; none where no display's parts them.
    fn period(&self) -> Option<Duration> {
        let (gap, refreshes) = self.line()?;
        let period = gap / refreshes;
        (GAP_RANGE.0..=GAP_RANGE.1)
            .contains(&period)
            .then_some(period)
    }

    /// The time between the last two refreshes timed, and how many refreshes part them: their
    /// counts wrap.
    fn line(&self) -> Option<(Duration, u32)> {
        let ((count, at), (count_before, before)) = (self.timed?, self.before?);
        let refreshes = count.wrapping_sub(count_before).max(1);
        Some((at.saturating_duration_since(before), refreshes))
    }

    /// When the refresh counted `refresh` came: the last timed, or on the line that the last two
    /// timed draw.
    fn time_of(&self, refresh: u32) -> Option<Instant> {
        let (count, at) = self.timed?;
        let after = i64::from(refresh.wrapping_sub(count).cast_signed());
        if after == 0 {
            return Some(at);
        }
        self.period()?;
        // Not the period itself, whose rounding would grow with each refresh of a long rest.
        let (gap, refreshes) = self.line()?;
        let nanos = i128::from(at.as_nanos())
            + gap.as_nanos().cast_signed() * i128::from(after) / i128::from(refreshes);
        u64::try_from(nanos).ok().map(Instant::from_nanos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The image told, and when it showed.
    fn told(statistics: &mut Statistics, reading: Reading) -> Option<(u64, Instant)> {
        statistics
            .told(reading)
            .map(|told| (told.image, told.shown))
    }

    fn at(micros: u64) -> Instant {
        Instant::from_nanos(micros * 1_000)
    }

    /// The time of the tests' refresh counted `count`: one every 4 ms.
    fn refresh(count: u32) -> Instant {
        at(u64::from(count) * 4_000)
    }

    fn reading(present: u32, shown: u32, timed: u32) -> Reading {
        Reading {
            present,
            refresh: shown,
            timed: (timed, refresh(timed)),
        }
    }

    /// Presents numbered from 1, their images from 0, each ended 1 ms after the refresh of its
    /// image's number plus 100.
    fn presented(count: u32) -> Statistics {
        let mut statistics = Statistics::default();
        for image in 0..count {
            let ended = refresh(100 + image) + Duration::from_millis(1);
            statistics.presented(image + 1, u64::from(image), ended);
        }
        statistics
    }

    #[test]
    fn an_image_is_told_once_by_its_present_at_the_refresh_that_showed_it() {
        let mut statistics = presented(3);
        assert_eq!(
            told(&mut statistics, reading(1, 102, 102)),
            Some((0, refresh(102)))
        );
        assert_eq!(told(&mut statistics, reading(1, 102, 102)), None);
        // The second is let go of, its image followed by the third's before a reading told it.
        assert_eq!(
            told(&mut statistics, reading(3, 104, 104)),
            Some((2, refresh(104)))
        );
        assert_eq!(told(&mut statistics, reading(2, 103, 104)), None);
        assert!(statistics.waiting.is_empty());
    }

    #[test]
    fn a_refresh_other_than_the_one_timed_lies_on_the_line_of_two_timed() {
        let mut statistics = presented(3);
        // One refresh timed says nothing of another.
        assert_eq!(told(&mut statistics, reading(1, 102, 103)), None);
        assert_eq!(
            told(&mut statistics, reading(2, 103, 105)),
            Some((1, refresh(103)))
        );
        // After a rest of a million refreshes, the line is as exact.
        assert_eq!(
            told(&mut statistics, reading(3, 104, 1_000_105)),
            Some((2, refresh(104)))
        );
    }

    #[test]
    fn counts_that_wrap_keep_their_distance() {
        let mut statistics = Statistics::default();
        statistics.presented(u32::MAX, 7, at(1_000));
        statistics.presented(0, 8, at(5_000));
        let timed = |count, micros| (count, at(micros));
        assert_eq!(
            told(
                &mut statistics,
                Reading {
                    present: u32::MAX,
                    refresh: u32::MAX - 1,
                    timed: timed(u32::MAX - 1, 4_000),
                }
            ),
            Some((7, at(4_000)))
        );
        assert_eq!(
            told(
                &mut statistics,
                Reading {
                    present: 0,
                    refresh: u32::MAX,
                    timed: timed(1, 16_000),
                }
            ),
            Some((8, at(8_000)))
        );
    }

    #[test]
    fn what_cannot_be_true_is_not_told() {
        // The counts alone, their times left at zero, as on Windows Server 2025 without a card.
        let mut statistics = presented(2);
        let zero = Reading {
            present: 1,
            refresh: 0,
            timed: (0, at(0)),
        };
        assert_eq!(told(&mut statistics, zero), None);
        // Nor does it draw a line: one refresh timed after it says nothing of another.
        assert_eq!(told(&mut statistics, reading(2, 103, 105)), None);
        let mut statistics = presented(2);
        // An image shown before its present ended.
        assert_eq!(told(&mut statistics, reading(1, 99, 99)), None);
        // Two refreshes a second apart, of counts that follow each other: no display's period.
        let mut statistics = presented(2);
        assert_eq!(
            told(&mut statistics, reading(1, 102, 102)),
            Some((0, refresh(102)))
        );
        let far = Reading {
            present: 2,
            refresh: 104,
            timed: (103, refresh(102) + Duration::from_secs(1)),
        };
        assert_eq!(told(&mut statistics, far), None);
        // Counts that go back, as after another program filled the display.
        assert_eq!(told(&mut statistics, reading(2, 5, 4)), None);
    }

    #[test]
    fn presents_never_told_are_let_go_of() {
        let mut statistics = presented(40);
        assert_eq!(statistics.waiting.len(), WAITING);
        assert_eq!(told(&mut statistics, reading(1, 102, 102)), None);
        assert_eq!(
            told(&mut statistics, reading(40, 141, 141)),
            Some((39, refresh(141)))
        );
    }

    #[test]
    fn the_displays_period_is_told_from_two_refreshes_timed() {
        let mut statistics = presented(4);
        let mut period = |shown, timed| {
            let told = statistics.told(reading(shown - 101, shown, timed));
            told.expect("the image is told").period
        };
        assert_eq!(period(102, 102), None);
        // The image's gap is no matter: two refreshes apart, the period is one's.
        assert_eq!(period(104, 104), Some(Duration::from_millis(4)));
    }

    #[test]
    fn the_same_refresh_timed_twice_keeps_the_line() {
        let mut statistics = presented(3);
        assert_eq!(told(&mut statistics, reading(9, 0, 102)), None);
        assert_eq!(told(&mut statistics, reading(9, 0, 105)), None);
        assert_eq!(told(&mut statistics, reading(9, 0, 105)), None);
        assert_eq!(
            told(&mut statistics, reading(2, 103, 105)),
            Some((1, refresh(103)))
        );
    }

    #[test]
    fn counts_that_start_anew_draw_no_line_from_the_ones_before() {
        let mut statistics = presented(3);
        assert_eq!(told(&mut statistics, reading(9, 0, 102)), None);
        statistics.disjoint();
        // The refresh timed alone is known, no other, until another is timed.
        assert_eq!(told(&mut statistics, reading(1, 103, 105)), None);
        assert_eq!(
            told(&mut statistics, reading(2, 106, 106)),
            Some((1, refresh(106)))
        );
        let last = statistics.told(reading(3, 107, 107));
        assert_eq!(
            last.and_then(|told| told.period),
            Some(Duration::from_millis(4))
        );
    }
}
