//! The clipboard's text on its way between programs on Linux: how long each transfer may last, how
//! many at once, and how long the run's end waits for them, on Wayland and X11 alike
//! (`docs/adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md`);
//! and the pipes that Wayland's programs give each other: read and written as each pipe allows,
//! within the loop's own wait, never blocking it nor turning the host meanwhile (`crate::wait`).
//! Another program holds the other end, and may be slow, silent or gone: each transfer has its end,
//! whatever that program does.

use std::os::fd::{AsFd, OwnedFd};
use std::sync::Arc;
use std::time::Duration;

use rustix::event::{PollFd, PollFlags};
use rustix::io::{Errno, ioctl_fionbio, read, write};
use uwui_types::time::Instant;

use crate::ClipboardRead;
use crate::clipboard::{MOST_READ, text_of};

/// How long a program that writes the text may stay silent, and take in all: the person who
/// pasted has moved on by then.
const SILENT_READ: Duration = Duration::from_secs(5);
const LONGEST_READ: Duration = Duration::from_secs(30);
/// How long a program that reads the text may take none of it: one that asked and forgot.
const SILENT_WRITE: Duration = Duration::from_secs(30);
/// The most transfers of each kind at once; one more is refused.
pub(crate) const MOST_AT_ONCE: usize = 16;
/// The most bytes that one transfer moves before the loop looks at the rest: under a millisecond.
const AT_A_TIME: usize = 1 << 20;

/// How long after a copy the program, ending, lets a clipboard manager read it; and how long it
/// goes on, at most, writing to a program that reads.
const HANDED_OVER: Duration = Duration::from_millis(200);
const LONGEST_END: Duration = Duration::from_secs(1);

/// When a read that `started`, its program's `last` sign of life then, is given up.
pub(crate) fn read_due(started: Instant, last: Instant) -> Instant {
    (last + SILENT_READ).min(started + LONGEST_READ)
}

/// When a write is given up, whose program `last` took some of the text then.
pub(crate) fn write_due(last: Instant) -> Instant {
    last + SILENT_WRITE
}

/// Until when the program, which ends at `ending`, lets others read what it copied, as asked at
/// each step of its wait: a moment after it `copied` what it still holds, longer while it `writes`
/// it to another; none once nothing is left to wait for.
pub(crate) fn end_waits(
    ending: Instant,
    now: Instant,
    copied: Option<Instant>,
    writes: bool,
) -> Option<Instant> {
    let longest = ending + LONGEST_END;
    let due = if writes {
        longest
    } else {
        (copied? + HANDED_OVER).min(longest)
    };
    (now < due).then_some(due)
}

/// Another program's text, being read.
struct Reading {
    read: ClipboardRead,
    pipe: OwnedFd,
    bytes: Vec<u8>,
    /// When it started, and when bytes last came.
    started: Instant,
    last: Instant,
}

/// The program's text, being written to another.
struct Writing {
    pipe: OwnedFd,
    text: Arc<str>,
    written: usize,
    /// When bytes were last taken.
    last: Instant,
}

/// The transfers under way, and the answers of the reads that ended.
#[derive(Default)]
pub(crate) struct Transfers {
    readings: Vec<Reading>,
    writings: Vec<Writing>,
    answers: Vec<(ClipboardRead, Option<String>)>,
}

/// How far a transfer went.
enum Went {
    /// The pipe gives or takes no more for now.
    On,
    /// It ended, well or not.
    Ended,
}

impl Transfers {
    /// Reads the answer of `read` from `pipe`, until its other end closes.
    pub(crate) fn read(&mut self, read: ClipboardRead, pipe: OwnedFd, now: Instant) {
        if let Err(error) = ioctl_fionbio(&pipe, true) {
            tracing::warn!(%error, "the clipboard's pipe cannot be read without blocking");
            return self.answer(read, None);
        }
        self.readings.push(Reading {
            read,
            pipe,
            bytes: Vec::new(),
            started: now,
            last: now,
        });
    }

    /// Writes `text` to `pipe`, then closes it; past [`MOST_AT_ONCE`], closes it at once.
    pub(crate) fn write(&mut self, text: Arc<str>, pipe: OwnedFd, now: Instant) {
        if self.writings.len() >= MOST_AT_ONCE {
            tracing::warn!("too many programs read the clipboard at once: one is given nothing");
            return;
        }
        if let Err(error) = ioctl_fionbio(&pipe, true) {
            tracing::warn!(%error, "the clipboard's pipe cannot be written without blocking");
            return;
        }
        self.writings.push(Writing {
            pipe,
            text,
            written: 0,
            last: now,
        });
    }

    /// Answers `read` with `text`.
    pub(crate) fn answer(&mut self, read: ClipboardRead, text: Option<String>) {
        self.answers.push((read, text));
    }

    /// The answers since they were last taken.
    pub(crate) fn take_answers(&mut self) -> Vec<(ClipboardRead, Option<String>)> {
        std::mem::take(&mut self.answers)
    }

    pub(crate) fn answered(&self) -> bool {
        !self.answers.is_empty()
    }

    pub(crate) fn readings(&self) -> usize {
        self.readings.len()
    }

    pub(crate) fn writes(&self) -> bool {
        !self.writings.is_empty()
    }

    pub(crate) fn under_way(&self) -> bool {
        !self.readings.is_empty() || !self.writings.is_empty()
    }

    /// The pipes to wait for.
    pub(crate) fn pipes(&self) -> impl Iterator<Item = PollFd<'_>> {
        let readings = self.readings.iter().map(|each| (&each.pipe, PollFlags::IN));
        let writings = self
            .writings
            .iter()
            .map(|each| (&each.pipe, PollFlags::OUT));
        readings
            .chain(writings)
            .map(|(pipe, flags)| PollFd::from_borrowed_fd(pipe.as_fd(), flags))
    }

    /// When the first of the transfers is given up, if nothing moves until then.
    pub(crate) fn deadline(&self) -> Option<Instant> {
        let readings = self.readings.iter().map(Reading::due);
        let writings = self.writings.iter().map(Writing::due);
        readings.chain(writings).min()
    }

    /// Moves each transfer as far as its pipe allows at `now`, and gives up those past their time.
    pub(crate) fn advance(&mut self, now: Instant) {
        let answers = &mut self.answers;
        self.readings
            .retain_mut(|reading| match reading.advance(now) {
                Ok(Went::On) if now < reading.due() => true,
                Ok(Went::On) => {
                    tracing::warn!("the program that holds the clipboard does not give its text");
                    answers.push((reading.read, None));
                    false
                }
                Ok(Went::Ended) => {
                    let text = text_of(std::mem::take(&mut reading.bytes));
                    answers.push((reading.read, text));
                    false
                }
                Err(error) => {
                    tracing::warn!(%error, "the clipboard's text cannot be read");
                    answers.push((reading.read, None));
                    false
                }
            });
        self.writings
            .retain_mut(|writing| match writing.advance(now) {
                Ok(Went::On) => now < writing.due(),
                Ok(Went::Ended) => false,
                Err(error) => {
                    // The other program closed its end: it wants no more.
                    tracing::debug!(%error, "a program left the clipboard's text unread");
                    false
                }
            });
    }
}

impl Reading {
    fn due(&self) -> Instant {
        read_due(self.started, self.last)
    }

    fn advance(&mut self, now: Instant) -> Result<Went, std::io::Error> {
        let mut chunk = [0_u8; 1 << 16];
        let mut moved = 0;
        while moved < AT_A_TIME {
            match read(&self.pipe, &mut chunk) {
                Ok(0) => return Ok(Went::Ended),
                Ok(count) => {
                    if self.bytes.len() + count > MOST_READ {
                        return Err(std::io::Error::other(format!(
                            "it is of more than {MOST_READ} bytes"
                        )));
                    }
                    self.bytes.extend_from_slice(&chunk[..count]);
                    self.last = now;
                    moved += count;
                }
                Err(Errno::AGAIN) => break,
                Err(Errno::INTR) => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(Went::On)
    }
}

impl Writing {
    fn due(&self) -> Instant {
        write_due(self.last)
    }

    fn advance(&mut self, now: Instant) -> Result<Went, std::io::Error> {
        let mut moved = 0;
        loop {
            let left = &self.text.as_bytes()[self.written..];
            if left.is_empty() {
                return Ok(Went::Ended);
            }
            if moved >= AT_A_TIME {
                return Ok(Went::On);
            }
            // A closed end answers `EPIPE`: Rust's programs ignore the signal.
            match write(&self.pipe, left) {
                Ok(count) => {
                    self.written += count;
                    self.last = now;
                    moved += count;
                }
                Err(Errno::AGAIN) => return Ok(Went::On),
                Err(Errno::INTR) => {}
                Err(error) => return Err(error.into()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use rustix::pipe::{PipeFlags, pipe_with};

    use super::*;

    const START: Instant = Instant::from_nanos(1_000_000_000);

    /// A pipe: the end read, the end written.
    fn pipe() -> (OwnedFd, OwnedFd) {
        pipe_with(PipeFlags::CLOEXEC).expect("a pipe")
    }

    /// A read under way, and the other program's end.
    fn reading() -> (Transfers, OwnedFd) {
        let (ours, theirs) = pipe();
        let mut transfers = Transfers::default();
        transfers.read(ClipboardRead(1), ours, START);
        (transfers, theirs)
    }

    fn after(seconds: u64) -> Instant {
        START + Duration::from_secs(seconds)
    }

    #[test]
    fn a_text_that_comes_in_parts_is_answered_once_whole() {
        let (mut transfers, theirs) = reading();
        transfers.advance(START);
        assert!(!transfers.answered());
        // Cut within a character.
        write(&theirs, b"caf\xc3").expect("written");
        transfers.advance(after(1));
        write(&theirs, b"\xa9").expect("written");
        transfers.advance(after(2));
        assert!(!transfers.answered(), "its end has not come");
        drop(theirs);
        transfers.advance(after(3));
        assert_eq!(
            transfers.take_answers(),
            [(ClipboardRead(1), Some("café".to_owned()))]
        );
        assert!(!transfers.under_way());
        assert_eq!(transfers.deadline(), None);
    }

    #[test]
    fn an_end_without_a_byte_is_no_text() {
        let (mut transfers, theirs) = reading();
        drop(theirs);
        transfers.advance(START);
        assert_eq!(transfers.take_answers(), [(ClipboardRead(1), None)]);
    }

    #[test]
    fn a_silent_program_is_given_up_and_a_slow_one_at_last() {
        let (mut transfers, _theirs) = reading();
        assert_eq!(transfers.deadline(), Some(after(5)));
        transfers.advance(after(4));
        assert!(!transfers.answered());
        transfers.advance(after(5));
        assert_eq!(transfers.take_answers(), [(ClipboardRead(1), None)]);

        // One byte every four seconds: never silent, and given up all the same, its part not pasted.
        let (mut transfers, theirs) = reading();
        for turn in 1..8 {
            write(&theirs, b"a").expect("written");
            transfers.advance(after(turn * 4));
            assert!(!transfers.answered(), "at {} s", turn * 4);
        }
        assert_eq!(transfers.deadline(), Some(after(30)));
        transfers.advance(after(30));
        assert_eq!(transfers.take_answers(), [(ClipboardRead(1), None)]);
    }

    #[test]
    fn a_text_without_end_is_given_up_at_the_most_read() {
        let (mut transfers, theirs) = reading();
        ioctl_fionbio(&theirs, true).expect("set");
        let chunk = [b'a'; 1 << 16];
        let mut given = 0;
        while !transfers.answered() {
            assert!(given <= MOST_READ + (1 << 20), "read without a bound");
            while let Ok(count) = write(&theirs, &chunk) {
                given += count;
            }
            transfers.advance(START);
        }
        assert_eq!(transfers.take_answers(), [(ClipboardRead(1), None)]);
        assert!(!transfers.under_way());
    }

    #[test]
    fn a_text_larger_than_the_pipe_is_written_as_it_is_read() {
        let (theirs, ours) = pipe();
        let text: Arc<str> = "0123456789".repeat(200_000).into();
        let mut transfers = Transfers::default();
        transfers.write(Arc::clone(&text), ours, START);
        let mut taken = Vec::new();
        let mut chunk = [0; 1 << 16];
        loop {
            transfers.advance(START);
            match read(&theirs, &mut chunk).expect("read") {
                0 => break,
                count => taken.extend_from_slice(&chunk[..count]),
            }
        }
        assert!(taken == text.as_bytes(), "{} bytes taken", taken.len());
        assert!(!transfers.under_way());
    }

    #[test]
    fn a_program_that_reads_no_more_or_leaves_is_given_up() {
        let text: Arc<str> = "a".repeat(1 << 20).into();
        let (_theirs, ours) = pipe();
        let mut transfers = Transfers::default();
        transfers.write(Arc::clone(&text), ours, START);
        transfers.advance(after(1));
        assert_eq!(transfers.deadline(), Some(after(31)));
        transfers.advance(after(30));
        assert!(transfers.writes());
        transfers.advance(after(31));
        assert!(!transfers.writes());

        let (theirs, ours) = pipe();
        transfers.write(text, ours, START);
        drop(theirs);
        transfers.advance(START);
        assert!(!transfers.writes());
    }

    #[test]
    fn the_programs_end_waits_for_a_fresh_copy_or_a_reader_alone_and_never_long() {
        let at = |millis: u64| Instant::from_nanos((10_000 + millis) * 1_000_000);
        let end = at(0);
        // Nothing copied, or long ago: at once.
        assert_eq!(end_waits(end, end, None, false), None);
        assert_eq!(end_waits(at(300), at(300), Some(at(0)), false), None);
        // Copied just before: what remains of a clipboard manager's time.
        assert_eq!(end_waits(at(50), at(50), Some(at(0)), false), Some(at(200)));
        assert_eq!(end_waits(at(50), at(200), Some(at(0)), false), None);
        // A program reads: until it ends, a second at most.
        assert_eq!(end_waits(end, at(500), None, true), Some(at(1000)));
        assert_eq!(end_waits(end, at(1000), None, true), None);
    }

    #[test]
    fn the_programs_that_read_at_once_are_bounded() {
        let text: Arc<str> = "a".into();
        let mut transfers = Transfers::default();
        let ends: Vec<OwnedFd> = (0..=MOST_AT_ONCE)
            .map(|_| {
                let (theirs, ours) = pipe();
                transfers.write(Arc::clone(&text), ours, START);
                theirs
            })
            .collect();
        // The one too many finds its pipe closed, before anything moves.
        assert_eq!(read(&ends[MOST_AT_ONCE], &mut [0; 8]), Ok(0));
        assert_eq!(transfers.pipes().count(), MOST_AT_ONCE);
    }
}
