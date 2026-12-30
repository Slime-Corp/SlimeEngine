//! What the game and cargo write, line by line, held to what the console keeps.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};

/// How many lines of the game's log the console keeps.
pub(crate) const CONSOLE_LINES: usize = 500;

/// The lines of the game's log that the editor has not taken yet, the last ones: a game that logs
/// without end, faster than the editor's frames show it, fills neither its memory nor its frames.
#[derive(Debug, Default)]
pub(super) struct Log {
    lines: VecDeque<String>,
    /// The bytes of `lines`.
    bytes: usize,
    /// How many lines before them were left out since the last were taken.
    left_out: u64,
}

impl Log {
    /// The most bytes of lines kept, but that the last line is, whatever its length.
    const MOST: usize = 256 * 1024;

    /// Keeps `lines` after the others, as many of the last as the console shows; whether there were
    /// none, which the editor has to be told.
    pub(super) fn keep(&mut self, lines: Vec<String>) -> bool {
        let first = self.lines.is_empty();
        for line in lines {
            self.bytes += line.len();
            self.lines.push_back(line);
            while self.lines.len() > CONSOLE_LINES
                || self.bytes > Self::MOST && self.lines.len() > 1
            {
                let oldest = self.lines.pop_front().unwrap_or_default();
                self.bytes -= oldest.len();
                self.left_out += 1;
            }
        }
        first && !self.lines.is_empty()
    }

    /// The lines kept, after one that says how many were left out, if any.
    pub(super) fn take(&mut self) -> Vec<String> {
        let Self {
            lines, left_out, ..
        } = std::mem::take(self);
        let said = (left_out > 0).then(|| {
            format!(
                "({left_out} lines left out here: the game writes them faster than they are shown)"
            )
        });
        said.into_iter().chain(lines).collect()
    }
}

/// The most bytes of one line of a program's that the editor keeps.
const LINE_MOST: u64 = 64 * 1024;

/// The lines of `output`, a program's, until it closes it: its bytes that are not UTF-8 replaced,
/// since a driver or a library may write them, and a line past [`LINE_MOST`] cut there.
pub(super) fn lines_of(output: impl Read) -> impl Iterator<Item = String> {
    let mut output = BufReader::new(output);
    std::iter::from_fn(move || {
        let mut line = Vec::new();
        let read = (&mut output)
            .take(LINE_MOST)
            .read_until(b'\n', &mut line)
            .ok()?;
        if read == 0 {
            return None;
        }
        if line.last() == Some(&b'\n') {
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
        } else if read as u64 == LINE_MOST {
            output.skip_until(b'\n').ok()?;
        }
        Some(String::from_utf8_lossy(&line).into_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A driver or a library may write to the game's standard error what is not text, or without end:
    /// the console goes on, and the game never waits for a pipe that nobody reads.
    #[test]
    fn a_program_s_lines_go_on_past_one_that_is_no_text_or_too_long() {
        let long = vec![b'x'; 3 * LINE_MOST as usize];
        let written = [b"one\r\n\xff!\n\n".as_slice(), &long, b"\nthree\nlast"].concat();
        let lines: Vec<String> = lines_of(&written[..]).collect();
        let cut = "x".repeat(LINE_MOST as usize);
        assert_eq!(lines, ["one", "\u{fffd}!", "", &cut, "three", "last"]);
    }

    #[test]
    fn a_log_that_no_frame_takes_keeps_its_last_lines_and_says_how_many_it_left_out() {
        let mut log = Log::default();
        assert!(!log.keep(Vec::new()));
        assert!(log.keep(vec!["0".to_owned()]), "the first is told of");
        assert!(!log.keep(vec!["1".to_owned()]), "once");
        assert_eq!(log.take(), ["0", "1"]);
        assert!(log.take().is_empty());
        assert!(
            log.keep(
                (0..CONSOLE_LINES + 7)
                    .map(|line| line.to_string())
                    .collect()
            )
        );
        let lines = log.take();
        assert_eq!(lines.len(), CONSOLE_LINES + 1);
        assert!(lines[0].starts_with("(7 lines left out"), "{}", lines[0]);
        assert_eq!(lines[1], "7");
        // Long lines, as many as their bytes let, and the last whatever its length.
        let long = "x".repeat(Log::MOST / 2);
        log.keep(vec![long.clone(), long.clone(), long]);
        assert_eq!(log.take().len(), 3);
        log.keep(vec!["y".repeat(2 * Log::MOST)]);
        assert_eq!(log.take().len(), 1);
        assert_eq!((log.bytes, log.left_out), (0, 0));
    }
}
