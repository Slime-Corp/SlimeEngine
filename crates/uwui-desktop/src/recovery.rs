//! How often the host makes its device and its window's surface again, and when: part of the
//! host's core, which knows no platform and reads no clock, every time given to it
//! (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`,
//! `docs/adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md`,
//! `docs/adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md`).
//!
//! - A lost device is replaced at once, three times within five minutes: a device lost again at
//!   once, or soon after each new one, will not stay, and the fourth loss ends the run. Where no
//!   device opens, as while a driver is updated or a GPU comes back, another is asked for after
//!   waits that double, from a second to 32: seven attempts, which count as the one loss, then the
//!   run ends, about a minute after it. No event hastens them.
//! - A surface given up is made again a second later, or at once at an event that may change it,
//!   the window resized or its scale changed; after an attempt that failed, only after a wait that
//!   doubles, which no event hastens. The fourth surface given up or attempt failed within five
//!   minutes ends the run.
//!
//! Adapted from the engine's windowed loop (`crates/slime-app/src/windowed.rs`, its `Budget` and
//! `Remake`), under uwui's licence, its owner the author of both (ADR-0270).

use std::time::Duration;

use uwui::time::Instant;

/// How many of one kind of loss the run recovers from within [`WINDOW`]: the one past it ends the
/// run.
pub(crate) const MAX_RECOVERIES: usize = 3;

/// The time within which the run recovers from [`MAX_RECOVERIES`] losses of one kind.
pub(crate) const WINDOW: Duration = Duration::from_secs(5 * 60);

/// The first wait before a surface given up is made again; each attempt that fails doubles it.
const FIRST_REMAKE_WAIT: Duration = Duration::from_secs(1);

/// The wait after the first attempt to replace a lost device, which comes at once; each attempt that
/// fails doubles it, up to [`LAST_DEVICE_WAIT`].
const FIRST_DEVICE_WAIT: Duration = Duration::from_secs(1);

/// The last wait for a device: the attempt after it is the last, 63 s after the loss.
const LAST_DEVICE_WAIT: Duration = Duration::from_secs(32);

/// The losses of one kind that the run recovered from, within [`WINDOW`].
#[derive(Debug, Default)]
pub(crate) struct Budget {
    /// When each was spent, within `WINDOW`.
    spent: Vec<Instant>,
}

impl Budget {
    /// Spends one at `now`: whether the run may recover from it.
    pub(crate) fn spend(&mut self, now: Instant) -> bool {
        self.spent.retain(|&spent| now - spent < WINDOW);
        let left = self.spent.len() < MAX_RECOVERIES;
        self.spent.push(now);
        left
    }
}

/// What the host does about its device lost: when it asks for another, and whether the run goes on.
#[derive(Debug, Default)]
pub(crate) struct Replacement {
    /// The devices lost: one each, however many attempts it takes to replace it.
    budget: Budget,
    /// The wait after the last attempt, which failed; zero before the first.
    wait: Duration,
    /// When that wait ends; none before the first attempt, which comes at once.
    next: Option<Instant>,
}

impl Replacement {
    /// The device was found lost at `now`: whether the run goes on.
    pub(crate) fn lost(&mut self, now: Instant) -> bool {
        self.start_again();
        self.budget.spend(now)
    }

    /// The next attempt is the first again: after a loss, or while no window is there to draw into,
    /// which the wait would be for.
    pub(crate) fn start_again(&mut self) {
        self.wait = Duration::ZERO;
        self.next = None;
    }

    /// Has `open` open another device, if an attempt is due at `now`: the device, or none while the
    /// host waits for the next attempt.
    ///
    /// # Errors
    ///
    /// Why the last attempt failed: the run ends.
    pub(crate) fn attempt<D, E: std::fmt::Display>(
        &mut self,
        now: Instant,
        open: impl FnOnce() -> Result<D, E>,
    ) -> Result<Option<D>, E> {
        if self.next.is_some_and(|next| now < next) {
            return Ok(None);
        }
        match open() {
            Ok(device) => {
                self.start_again();
                Ok(Some(device))
            }
            Err(cause) if self.wait >= LAST_DEVICE_WAIT => Err(cause),
            Err(cause) => {
                self.wait = (self.wait * 2).max(FIRST_DEVICE_WAIT);
                self.next = Some(now + self.wait);
                tracing::warn!(
                    %cause,
                    wait = ?self.wait,
                    "no new GPU device replaces the lost one yet: the windows hold their frames"
                );
                Ok(None)
            }
        }
    }

    /// When the next attempt comes, which alone wakes the host for the lost device; none where it
    /// waits for none.
    pub(crate) fn next(&self) -> Option<Instant> {
        self.next
    }
}

/// What the host does about a surface given up: when it makes it again, and whether the run goes
/// on.
#[derive(Debug, Default)]
pub(crate) struct Remake {
    /// The surfaces given up and the attempts that failed.
    budget: Budget,
    /// When the surface given up is made again next; none while the surface shows images.
    next: Option<Instant>,
    /// The wait after the last attempt.
    wait: Duration,
    /// Whether an attempt failed since the surface was given up: events no longer hasten the next.
    failed: bool,
}

impl Remake {
    /// The surface was found given up at `now`: whether the run goes on. The first attempt to make
    /// it again comes [`FIRST_REMAKE_WAIT`] later.
    pub(crate) fn given_up(&mut self, now: Instant) -> bool {
        self.wait = FIRST_REMAKE_WAIT;
        self.next = Some(now + self.wait);
        self.failed = false;
        self.budget.spend(now)
    }

    /// An attempt at `now` failed: whether the run goes on. The next waits twice as long.
    pub(crate) fn failed(&mut self, now: Instant) -> bool {
        self.wait *= 2;
        self.next = Some(now + self.wait);
        self.failed = true;
        self.budget.spend(now)
    }

    /// The surface shows images again.
    pub(crate) fn made(&mut self) {
        self.next = None;
    }

    /// An event at `now` that may change the surface: the next attempt comes at once, unless one
    /// failed since the surface was given up.
    pub(crate) fn soon(&mut self, now: Instant) {
        if let Some(next) = &mut self.next
            && !self.failed
        {
            *next = (*next).min(now);
        }
    }

    /// When the surface given up is made again next; none while it shows images.
    pub(crate) fn next(&self) -> Option<Instant> {
        self.next
    }

    /// Whether an attempt is due at `now`.
    pub(crate) fn due(&self, now: Instant) -> bool {
        self.next.is_some_and(|next| next <= now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seconds: u64) -> Instant {
        Instant::from_nanos(seconds * 1_000_000_000)
    }

    #[test]
    fn the_fourth_loss_within_five_minutes_ends_the_run_and_older_ones_are_forgotten() {
        let mut budget = Budget::default();
        for second in 0..3 {
            assert!(budget.spend(at(second)), "loss {second}");
        }
        assert!(!budget.spend(at(3)), "the fourth within five minutes");
        // Five minutes after the first three, they no longer count; the fourth still does.
        let later = at(3) + (WINDOW - Duration::from_secs(1));
        assert!(budget.spend(later));
        assert!(budget.spend(later));
        assert!(!budget.spend(later), "the fourth and two since count");
    }

    /// Asks `adapter` for a device at `seconds`, then at each time that the rule wakes the host for,
    /// as the host does: the seconds of its attempts, and what came of the last.
    fn attempts(
        replacement: &mut Replacement,
        seconds: u64,
        mut adapter: impl FnMut() -> Result<&'static str, &'static str>,
    ) -> (Vec<u64>, Result<&'static str, &'static str>) {
        let mut now = at(seconds);
        let mut asked = Vec::new();
        loop {
            let came = replacement.attempt(now, || {
                asked.push(now.as_nanos() / 1_000_000_000);
                adapter()
            });
            match came {
                Ok(Some(device)) => return (asked, Ok(device)),
                Ok(None) => now = replacement.next().expect("the host waits for an attempt"),
                Err(cause) => return (asked, Err(cause)),
            }
        }
    }

    #[test]
    fn a_device_that_comes_back_at_the_third_attempt_replaces_the_lost_one() {
        let mut replacement = Replacement::default();
        assert!(replacement.lost(at(10)));
        let mut answers = ["away", "away"].into_iter();
        let (asked, came) = attempts(&mut replacement, 10, || {
            answers.next().map_or(Ok("a device"), Err)
        });
        assert_eq!(asked, [10, 11, 13], "at once, then after waits that double");
        assert_eq!(came, Ok("a device"));
        assert_eq!(replacement.next(), None, "nothing wakes the host any more");
        // Its three attempts count as one loss: two more are replaced, the fourth is not.
        assert!(replacement.lost(at(20)));
        // The first attempt of a new loss comes at once, whatever the waits before.
        assert_eq!(attempts(&mut replacement, 20, || Ok("a device")).0, [20]);
        assert!(replacement.lost(at(30)));
        assert!(!replacement.lost(at(40)));
    }

    #[test]
    fn a_device_that_never_comes_back_ends_the_run_after_about_a_minute() {
        let mut replacement = Replacement::default();
        assert!(replacement.lost(at(0)));
        let (asked, came) = attempts(&mut replacement, 0, || Err("away"));
        assert_eq!(asked, [0, 1, 3, 7, 15, 31, 63]);
        assert_eq!(came, Err("away"));
    }

    #[test]
    fn a_turn_between_two_attempts_for_a_device_makes_none() {
        let mut replacement = Replacement::default();
        assert!(replacement.lost(at(0)));
        assert_eq!(
            replacement.attempt(at(0), || Err::<(), _>("away")),
            Ok(None)
        );
        let early = Instant::from_nanos(999_999_999);
        let none: Result<Option<()>, &str> =
            replacement.attempt(early, || panic!("an attempt before its time"));
        assert_eq!(none, Ok(None));
        assert_eq!(replacement.next(), Some(at(1)));
    }

    #[test]
    fn without_a_window_the_attempts_for_a_device_start_again_with_the_next_one() {
        let mut replacement = Replacement::default();
        assert!(replacement.lost(at(0)));
        for second in [0, 1, 3] {
            assert_eq!(
                replacement.attempt(at(second), || Err::<(), _>("away")),
                Ok(None)
            );
        }
        // The last window closed: nothing wakes the host.
        replacement.start_again();
        assert_eq!(replacement.next(), None);
        // Another opens an hour later: a whole minute of attempts, the first at once.
        let (asked, _) = attempts(&mut replacement, 3600, || Err("away"));
        assert_eq!(asked.len(), 7);
        assert_eq!(asked[..2], [3600, 3601]);
    }

    #[test]
    fn a_surface_given_up_is_made_again_after_a_wait_that_an_event_hastens() {
        let mut remake = Remake::default();
        assert_eq!(remake.next(), None);
        assert!(remake.given_up(at(10)));
        assert!(!remake.due(at(10)));
        assert_eq!(remake.next(), Some(at(11)));
        assert!(remake.due(at(11)));
        // The window resized: at once.
        remake.soon(Instant::from_nanos(10_200_000_000));
        assert!(remake.due(Instant::from_nanos(10_200_000_000)));
        remake.made();
        assert_eq!(remake.next(), None);
        assert!(!remake.due(at(20)));
        // An event while it shows images changes nothing.
        remake.soon(at(20));
        assert_eq!(remake.next(), None);
    }

    #[test]
    fn after_an_attempt_that_failed_the_wait_doubles_and_no_event_hastens_it() {
        let mut remake = Remake::default();
        assert!(remake.given_up(at(0)));
        assert!(remake.failed(at(1)));
        assert_eq!(remake.next(), Some(at(3)));
        remake.soon(at(2));
        assert!(!remake.due(at(2)), "an event does not hasten it");
        assert!(remake.failed(at(3)));
        assert_eq!(remake.next(), Some(at(7)));
        assert!(!remake.failed(at(7)), "the fourth spent ends the run");
    }
}
