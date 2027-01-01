//! The hours of use and the crashes counted, in the file `hours` of the crash directory.

use std::io;
use std::path::Path;

/// The file's name in the crash directory.
pub(super) const FILE: &str = "hours";

/// The file's first line, which names its version.
const HEADER: &str = "# hours 1";

/// The most that is read of the file, far more than it ever holds.
const MOST_BYTES: u64 = 4096;

/// The hours of use and the crashes counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Hours {
    /// The seconds that the runs lasted, without those that the machine slept. A run that ended
    /// without a word counts none, its length unknown, nor does one that a tool started.
    pub(super) seconds: u64,
    /// The runs ended, but for those that a tool started and that did not crash.
    pub(super) runs: u64,
    /// Those that did not end well.
    pub(super) crashes: u64,
}

impl Hours {
    /// The same with a run more, which lasted `seconds`, a crash if `crashed`. Each count stops at
    /// its largest value.
    pub(super) fn with_run(self, seconds: u64, crashed: bool) -> Self {
        Self {
            seconds: self.seconds.saturating_add(seconds),
            runs: self.runs.saturating_add(1),
            crashes: self.crashes.saturating_add(u64::from(crashed)),
        }
    }

    /// The share of the hours of use without a crash, from 0 to 1, each crash taking one hour: what
    /// the quality bar's budget bounds. None before the first hour, which tells nothing.
    pub(super) fn without_a_crash(self) -> Option<f64> {
        #[expect(clippy::cast_precision_loss, reason = "a share told to two decimals")]
        let (hours, crashes) = (self.seconds as f64 / 3600.0, self.crashes as f64);
        (hours >= 1.0).then(|| (1.0 - crashes / hours).max(0.0))
    }

    /// What `directory` counts: nothing yet where it has no file.
    ///
    /// # Errors
    ///
    /// A file that does not read, or of a later version, said: it is never written over.
    pub(super) fn read(directory: &Path) -> Result<Self, String> {
        let path = directory.join(FILE);
        match slime_files::read_text(&path, MOST_BYTES) {
            Ok(text) => Self::of(&text).map_err(|why| format!("{}: {why}", path.display())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(format!("{}: {error}", path.display())),
        }
    }

    /// Writes it in `directory`, whole or not at all.
    pub(super) fn write(self, directory: &Path) -> Result<(), slime_files::WriteError> {
        let text = format!(
            "{HEADER}\nseconds {}\nruns {}\ncrashes {}\n",
            self.seconds, self.runs, self.crashes
        );
        slime_files::write(&directory.join(FILE), text.as_bytes())
    }

    /// What `text` counts.
    fn of(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        match lines.next() {
            Some(HEADER) => {}
            Some(header) if header.starts_with("# hours ") => {
                return Err(format!("its version, `{header}`, is not this program's"));
            }
            _ => return Err("its first line names no version".to_owned()),
        }
        let mut hours = Self::default();
        for line in lines {
            let count = line
                .split_once(' ')
                .and_then(|(name, value)| Some((name, value.parse().ok()?)));
            match count {
                Some(("seconds", value)) => hours.seconds = value,
                Some(("runs", value)) => hours.runs = value,
                Some(("crashes", value)) => hours.crashes = value,
                _ => return Err(format!("its line `{line}` does not read")),
            }
        }
        Ok(hours)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crash_takes_an_hour_from_the_share() {
        let hours = |hours: u64, crashes| Hours {
            seconds: hours * 3600,
            runs: 1,
            crashes,
        };
        assert_eq!(hours(0, 1).without_a_crash(), None);
        assert_eq!(hours(1000, 0).without_a_crash(), Some(1.0));
        assert_eq!(hours(1000, 1).without_a_crash(), Some(0.999));
        assert_eq!(hours(2, 5).without_a_crash(), Some(0.0));
    }

    #[test]
    fn what_does_not_read_is_refused_never_taken_for_zero() {
        for damaged in [
            "",
            "seconds 5\n",
            "# hours 2\nseconds 5\n",
            "# hours 1\nseconds five\n",
            "# hours 1\nminutes 5\n",
            "# hours 1\nseconds 99999999999999999999999\n",
            "# hours 1\n\0\0\0\0",
        ] {
            assert!(Hours::of(damaged).is_err(), "{damaged:?}");
        }
        let most = Hours {
            seconds: u64::MAX,
            runs: u64::MAX,
            crashes: u64::MAX,
        };
        assert_eq!(most.with_run(9, true), most);
    }
}
