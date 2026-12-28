//! The host's clock (`docs/adr/0227-the-time-that-motion-reads.md`): one that counts the time that
//! the machine spends suspended, so that what the interface waits ten minutes for is due ten minutes
//! later, sleep or not; and the time suspended between two readings, from a clock that stops during
//! a suspend, which tells a resume.
//!
//! - Linux: `CLOCK_BOOTTIME`, against `CLOCK_MONOTONIC`, which stops; and the times of the clock
//!   that the compositor names for its presentations, placed on the host's.
//! - Windows: the performance counter, which counts sleep and hibernation, against the unbiased
//!   interrupt time, which does not; both read from the same counter of the processor. Taken from
//!   the engine's own clock (`crates/slime-app/src/host_clock.rs`), under uwui's licence, the owner's go
//!   (`docs/adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md`).
//!   A pointer's points come stamped by the same counter, read as they are. Where Windows tells a
//!   resume and the clocks part by less than [`RESUMED`], as perhaps on Modern Standby, where the
//!   machine never leaves its working state, the time since Windows' notice of the suspend is told
//!   instead (`docs/adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md`).
//! - macOS: `CLOCK_MONOTONIC_RAW`, against `CLOCK_UPTIME_RAW`, which stops, and which AppKit stamps
//!   its events and its display's refreshes with: [`Uptime`] places those on the host's clock.

use std::time::Duration;

use uwui_types::time::Instant;

/// The shortest time suspended that tells a resume: what parts the two clocks while the machine is
/// awake, the nanoseconds between two readings, is far below it.
const RESUMED: Duration = Duration::from_secs(1);

/// The time that the machine spends suspended, measured between two readings of both clocks, else,
/// on Windows, from its notices.
#[derive(Debug)]
pub(crate) struct Suspends {
    /// Both clocks at the last measure, in nanoseconds: the host's, then the one that stops.
    last: (u64, u64),
    /// When the system last told that it suspends, on the host's clock, in nanoseconds: forgotten
    /// at each resume told.
    suspending: Option<u64>,
    /// Whether the system told a resume since the last measure.
    notified: bool,
}

/// Both clocks read together, in nanoseconds: the host's, then the one that stops.
fn readings() -> (u64, u64) {
    (platform::host(), platform::running())
}

/// The host's clock now.
pub(crate) fn now() -> Instant {
    Instant::from_nanos(platform::host())
}

/// Windows' performance counter's `ticks`, as it stamps a pointer's point or DXGI a refresh, on the
/// host's clock.
#[cfg(windows)]
#[must_use]
pub fn performance_count(ticks: u64) -> Instant {
    Instant::from_nanos(platform::nanos(i64::try_from(ticks).unwrap_or(i64::MAX)))
}

#[cfg(target_os = "linux")]
mod platform {
    use rustix::time::{ClockId, Timespec, clock_gettime};

    /// Nanoseconds of a reading; both clocks count from the machine's start, never below zero.
    pub(super) fn nanos(time: Timespec) -> u64 {
        let seconds = u64::try_from(time.tv_sec).unwrap_or(0);
        let nanos = u64::try_from(time.tv_nsec).unwrap_or(0);
        seconds.saturating_mul(1_000_000_000).saturating_add(nanos)
    }

    /// `CLOCK_BOOTTIME`, served by the vDSO without a system call since Linux 5.3.
    pub(super) fn host() -> u64 {
        nanos(clock_gettime(ClockId::Boottime))
    }

    /// `CLOCK_MONOTONIC`, which stops during a suspend.
    pub(super) fn running() -> u64 {
        nanos(clock_gettime(ClockId::Monotonic))
    }
}

#[cfg(windows)]
mod platform {
    use std::sync::OnceLock;

    use windows_sys::Win32::System::Performance::{
        QueryPerformanceCounter, QueryPerformanceFrequency,
    };
    use windows_sys::Win32::System::WindowsProgramming::QueryUnbiasedInterruptTimePrecise;

    /// The performance counter's ticks a second, fixed at the system's start.
    fn frequency() -> u64 {
        static FREQUENCY: OnceLock<u64> = OnceLock::new();
        *FREQUENCY.get_or_init(|| {
            let mut frequency = 0_i64;
            #[expect(unsafe_code, reason = "a call to Windows' API")]
            // SAFETY: the pointer is to a live, aligned `i64` that the call writes; the call never
            // fails on Windows XP and later.
            unsafe {
                QueryPerformanceFrequency(&raw mut frequency);
            }
            u64::try_from(frequency).unwrap_or(1).max(1)
        })
    }

    /// The performance counter's `ticks` in nanoseconds.
    pub(super) fn nanos(ticks: i64) -> u64 {
        let ticks = u128::from(u64::try_from(ticks).unwrap_or(0));
        u64::try_from(ticks * 1_000_000_000 / u128::from(frequency())).unwrap_or(u64::MAX)
    }

    /// The performance counter, which counts sleep and hibernation.
    pub(super) fn host() -> u64 {
        let mut ticks = 0_i64;
        #[expect(unsafe_code, reason = "a call to Windows' API")]
        // SAFETY: the pointer is to a live, aligned `i64` that the call writes; the call never
        // fails on Windows XP and later.
        unsafe {
            QueryPerformanceCounter(&raw mut ticks);
        }
        nanos(ticks)
    }

    /// The unbiased interrupt time, in units of 100 ns, which stops during sleep and hibernation.
    pub(super) fn running() -> u64 {
        let mut hundreds = 0_u64;
        #[expect(unsafe_code, reason = "a call to Windows' API")]
        // SAFETY: the pointer is to a live, aligned `u64` that the call writes; the call exists
        // from Windows 10, which Direct3D 12 needs too.
        unsafe {
            QueryUnbiasedInterruptTimePrecise(&raw mut hundreds);
        }
        hundreds.saturating_mul(100)
    }
}

#[cfg(target_os = "macos")]
mod platform {
    /// The clock `id`, in nanoseconds: both count from the machine's start, never below zero.
    fn read(id: libc::clockid_t) -> u64 {
        let mut time = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        #[expect(unsafe_code, reason = "a call of macOS' C library")]
        // SAFETY: the pointer is to a live, aligned `timespec` that the call writes; it fails, and
        // leaves it at zero, for a clock that the system lacks alone, and macOS has both.
        unsafe {
            libc::clock_gettime(id, &raw mut time);
        }
        let seconds = u64::try_from(time.tv_sec).unwrap_or(0);
        let nanos = u64::try_from(time.tv_nsec).unwrap_or(0);
        seconds.saturating_mul(1_000_000_000).saturating_add(nanos)
    }

    /// `CLOCK_MONOTONIC_RAW`, which counts sleep.
    pub(super) fn host() -> u64 {
        read(libc::CLOCK_MONOTONIC_RAW)
    }

    /// `CLOCK_UPTIME_RAW`, which stops during sleep.
    pub(super) fn running() -> u64 {
        read(libc::CLOCK_UPTIME_RAW)
    }
}

/// How far the host's clock runs ahead of the one that stops during a sleep, by which a time that
/// macOS gives on the latter is placed on the former.
///
/// Both count the same ticks, so that only a sleep moves one from the other: the distance is kept
/// from one reading to the next, and a thread put aside between the two readings moves no time.
#[cfg(any(target_os = "macos", test))]
#[derive(Debug, Default)]
pub(crate) struct Uptime {
    /// In nanoseconds.
    ahead: u64,
}

#[cfg(any(target_os = "macos", test))]
impl Uptime {
    /// The time `seconds` of the clock that stops during a sleep, on the host's; none for one
    /// that is no time, as an event that a program made without one.
    #[cfg(target_os = "macos")]
    pub(crate) fn on_host(&mut self, seconds: f64) -> Option<Instant> {
        let uptime = Duration::try_from_secs_f64(seconds)
            .ok()
            .filter(|uptime| !uptime.is_zero())?;
        self.read(platform::running(), platform::host(), platform::running());
        let nanos = u64::try_from(uptime.as_nanos()).unwrap_or(u64::MAX);
        Some(Instant::from_nanos(nanos.saturating_add(self.ahead)))
    }

    /// Reads the distance from the host's clock, read at `host` between two readings of the other,
    /// `before` and `after`: moved only where it no longer lies between what they allow, or within
    /// a microsecond of it, for the clocks' rounding.
    fn read(&mut self, before: u64, host: u64, after: u64) {
        const ROUNDING: u64 = 1_000;
        let least = host.saturating_sub(after);
        let most = host.saturating_sub(before);
        let allowed = least.saturating_sub(ROUNDING)..=most.saturating_add(ROUNDING);
        if !allowed.contains(&self.ahead) {
            self.ahead = least.midpoint(most);
        }
    }
}

/// A platform's clock, by Linux's number of it, as `wp_presentation` names the one of its times.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Clock(rustix::time::ClockId);

#[cfg(target_os = "linux")]
impl Clock {
    /// The clock of Linux's number `raw`; none for a number that names no clock that every Linux
    /// gives.
    pub(crate) fn from_raw(raw: u32) -> Option<Self> {
        let raw = i32::try_from(raw).ok()?;
        rustix::time::ClockId::try_from(raw).ok().map(Self)
    }

    /// The time `nanos` of this clock, placed on the host's: both clocks read together now, the
    /// time moved by how far the host's runs ahead of this one. Off by the nanoseconds between the
    /// two readings; a time of `CLOCK_MONOTONIC` before a suspend is placed as if none came between.
    pub(crate) fn on_host(self, nanos_of_clock: u64) -> Instant {
        let host = platform::host();
        let this = platform::nanos(rustix::time::clock_gettime(self.0));
        Instant::from_nanos(
            host.saturating_sub(this.saturating_sub(nanos_of_clock))
                .saturating_add(nanos_of_clock.saturating_sub(this)),
        )
    }
}

impl Suspends {
    pub(crate) fn new() -> Self {
        Self {
            last: readings(),
            suspending: None,
            notified: false,
        }
    }

    /// The system told that it suspends, now.
    #[cfg_attr(
        not(windows),
        allow(dead_code, reason = "Windows' notices alone tell a suspend")
    )]
    pub(crate) fn suspending(&mut self) {
        self.suspending = Some(platform::host());
    }

    /// The system told that it resumed: the next measure tells it, from the clocks, else from the
    /// time since its notice of the suspend.
    #[cfg_attr(
        not(windows),
        allow(
            dead_code,
            reason = "Linux's notice turns the loop alone, and macOS' layer reads none yet"
        )
    )]
    pub(crate) fn notified(&mut self) {
        self.notified = true;
    }

    /// Whether the machine resumed since the last call, or since the clock was made, and how long
    /// it was suspended: [`RESUMED`] or more. A shorter time is not told, and counts no more.
    pub(crate) fn resumed(&mut self) -> Option<Duration> {
        self.resumed_at(readings())
    }

    /// [`Self::resumed`] at the readings `now`: how much more the host's clock went than the one
    /// that stops, off by the nanoseconds between the two readings; where that is too short and the
    /// system told a resume, the host's time since it told the suspend. Either told forgets the
    /// suspend's notice, and a resume told by the system forgets it too, so that no later resume is
    /// measured from it.
    fn resumed_at(&mut self, now: (u64, u64)) -> Option<Duration> {
        let host = now.0.saturating_sub(self.last.0);
        let running = now.1.saturating_sub(self.last.1);
        self.last = now;
        let by_clocks = Duration::from_nanos(host.saturating_sub(running));
        let notified = std::mem::take(&mut self.notified);
        let resumed = if by_clocks >= RESUMED {
            Some(by_clocks)
        } else if notified {
            self.suspending
                .map(|at| Duration::from_nanos(now.0.saturating_sub(at)))
                .filter(|since| *since >= RESUMED)
        } else {
            None
        };
        if resumed.is_some() || notified {
            self.suspending = None;
        }
        resumed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_goes_on_and_counts_no_suspend_while_the_machine_is_awake() {
        let mut suspends = Suspends::new();
        let first = now();
        std::thread::sleep(Duration::from_millis(2));
        assert!(now() - first >= Duration::from_millis(2));
        assert_eq!(suspends.resumed(), None);
    }

    #[test]
    fn a_resume_is_told_once_from_a_second_suspended() {
        let mut suspends = Suspends {
            last: (100, 100),
            suspending: None,
            notified: false,
        };
        // Awake: both clocks went alike.
        assert_eq!(suspends.resumed_at((5_000_000_100, 5_000_000_100)), None);
        // Just under a second suspended: not told, and not counted again later.
        assert_eq!(suspends.resumed_at((5_999_999_200, 5_000_000_200)), None);
        assert_eq!(suspends.resumed_at((6_000_000_200, 5_000_000_200)), None);
        // A second: told once, with its length.
        assert_eq!(
            suspends.resumed_at((7_000_000_200, 5_000_000_200)),
            Some(Duration::from_secs(1))
        );
        assert_eq!(suspends.resumed_at((7_000_000_300, 5_000_000_300)), None);
        // Eight hours.
        assert_eq!(
            suspends.resumed_at((28_807_000_000_300, 5_000_000_300)),
            Some(Duration::from_secs(8 * 3600))
        );
    }

    #[test]
    fn a_resume_that_the_clocks_miss_is_told_from_the_suspends_notice_once() {
        let mut suspends = Suspends {
            last: (100, 100),
            suspending: None,
            notified: false,
        };
        // Told suspending, then resumed 3 s later, the clocks having gone alike.
        suspends.suspending = Some(1_000_000_100);
        suspends.notified();
        assert_eq!(
            suspends.resumed_at((4_000_000_100, 4_000_000_100)),
            Some(Duration::from_secs(3))
        );
        // Once: a second notice finds no suspend to measure from.
        suspends.notified();
        assert_eq!(suspends.resumed_at((9_000_000_100, 9_000_000_100)), None);
        // A resume told under a second after the suspend is not told, and forgets the suspend.
        suspends.suspending = Some(9_000_000_100);
        suspends.notified();
        assert_eq!(suspends.resumed_at((9_500_000_100, 9_500_000_100)), None);
        assert_eq!(suspends.suspending, None);
        // The clocks' measure comes first, and forgets the suspend too.
        suspends.suspending = Some(9_500_000_100);
        assert_eq!(
            suspends.resumed_at((19_500_000_100, 11_500_000_100)),
            Some(Duration::from_secs(8))
        );
        assert_eq!(suspends.suspending, None);
        suspends.notified();
        assert_eq!(suspends.resumed_at((20_000_000_100, 12_000_000_100)), None);
        // A suspend told without its resume is no resume, at any later turn.
        suspends.suspending = Some(20_000_000_100);
        assert_eq!(suspends.resumed_at((60_000_000_100, 52_000_000_100)), None);
    }

    #[test]
    fn the_distance_of_the_two_clocks_moves_with_a_sleep_alone() {
        let mut uptime = Uptime::default();
        // Never slept: both alike, the readings 40 ns apart.
        uptime.read(1_000_000, 1_000_020, 1_000_040);
        assert_eq!(uptime.ahead, 0);
        // The thread put aside for 5 ms between the readings: the distance told could be anything
        // within, and stays.
        uptime.read(2_000_000, 7_000_000, 7_000_100);
        assert_eq!(uptime.ahead, 0);
        // An hour asleep.
        let hour = 3_600_000_000_000;
        uptime.read(8_000_000, 8_000_020 + hour, 8_000_040);
        assert!(uptime.ahead.abs_diff(hour) <= 20, "{}", uptime.ahead);
        // Kept, exactly, from then on.
        let ahead = uptime.ahead;
        uptime.read(9_000_000, 9_000_035 + hour, 9_000_060);
        assert_eq!(uptime.ahead, ahead);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_time_of_the_uptimes_clock_is_placed_on_the_hosts() {
        let mut uptime = Uptime::default();
        let then = (platform::running() - 3_000_000) as f64 / 1e9;
        let ago = now() - uptime.on_host(then).expect("a time");
        assert!(
            ago >= Duration::from_micros(2_990) && ago < Duration::from_millis(50),
            "{ago:?}"
        );
        // What an event made without a time says, and what no clock gives.
        assert_eq!(uptime.on_host(0.0), None);
        assert_eq!(uptime.on_host(-1.0), None);
        assert_eq!(uptime.on_host(f64::NAN), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_time_of_another_clock_is_placed_on_the_hosts() {
        use rustix::time::{ClockId, clock_gettime};

        use super::platform::nanos;

        // `CLOCK_MONOTONIC`, which compositors give: a time 3 ms ago is 3 ms ago on the host's.
        let monotonic = Clock::from_raw(1).expect("Linux's monotonic clock");
        let then = nanos(clock_gettime(ClockId::Monotonic)) - 3_000_000;
        let placed = monotonic.on_host(then);
        let ago = now() - placed;
        assert!(
            ago >= Duration::from_millis(3) && ago < Duration::from_millis(50),
            "{ago:?}"
        );
        // `CLOCK_MONOTONIC_RAW`, which Weston gives, runs apart from it.
        let raw = Clock::from_raw(4).expect("Linux's raw monotonic clock");
        let then = nanos(clock_gettime(ClockId::MonotonicRaw)) - 3_000_000;
        let ago = now() - raw.on_host(then);
        assert!(
            ago >= Duration::from_millis(3) && ago < Duration::from_millis(50),
            "{ago:?}"
        );
        // The host's own clock moves nothing.
        let host = Clock::from_raw(7).expect("Linux's boot time");
        let at = nanos(clock_gettime(ClockId::Boottime));
        assert_eq!(host.on_host(at).as_nanos().abs_diff(at) / 1_000_000, 0);
        // A number that names no clock.
        assert_eq!(Clock::from_raw(99), None);
        assert_eq!(Clock::from_raw(u32::MAX), None);
    }
}
