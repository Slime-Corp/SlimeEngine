//! The editor killed at any moment while it edits, as a crash ends it: nothing that it said was done
//! is lost (`docs/rules/engine/editor-journal.md`).
//!
//! The test runs its own program again as the editor, which edits without end and says each thing
//! done; kills it after a number of them and a time, both drawn at random; opens the level again; and
//! compares it with an editor that did the same and was never killed. The seed is printed, and
//! `SLIME_KILL_SEED` gives another: the same edits are made again, and the kills asked for at the same
//! moments, though the system does not run them to the instant.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use slime_app::Host;
use slime_assets::AssetId;
use slime_channel::Author;
use slime_world::PersistentId;

use super::Session;
use super::tests::Yard;
use crate::shared::Request;

/// The seed of CI's runs.
const SEED: u64 = 0x5eed_2026_1231;

/// How many times the editor is killed.
const ROUNDS: usize = 24;

/// The variable that tells the program run again that it is the editor: the yard's directory, the
/// seed, and the number of the first edit to make.
const EDITOR: &str = "SLIME_KILLED_EDITOR";

/// Xorshift: numbers that look random, the same for a seed.
struct Drawn(u64);

impl Drawn {
    fn below(&mut self, most: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % most
    }
}

/// The edits that a seed gives, one after another, whoever makes them. None undoes a step that was
/// saved: an editor that starts again with nothing to save has no history.
struct Edits {
    drawn: Drawn,
    number: usize,
    done: usize,
    undone: usize,
}

impl Edits {
    fn new(seed: u64) -> Self {
        Self {
            drawn: Drawn(seed),
            number: 0,
            done: 0,
            undone: 0,
        }
    }

    fn next(&mut self) -> Request {
        self.number += 1;
        let number = self.number;
        let drawn = self.drawn.below(20);
        // Some are long, so that the system writes them in several parts.
        let long = match self.drawn.below(6) {
            0 => 60_000,
            _ => 10,
        };
        let name = format!("{number} {}", "o".repeat(long));
        match drawn {
            0..=2 if self.done > 0 => {
                (self.done, self.undone) = (self.done - 1, self.undone + 1);
                Request::Undo
            }
            3..=4 if self.undone > 0 => {
                (self.done, self.undone) = (self.done + 1, self.undone - 1);
                Request::Redo
            }
            5..=6 => {
                (self.done, self.undone) = (0, 0);
                Request::Write
            }
            _ => {
                (self.done, self.undone) = (self.done + 1, 0);
                // Two commands: a step that lacks one is no step.
                let torch = format!("yard/torch-{number}");
                Request::Step {
                    label: format!("Step {number}"),
                    commands: vec![
                        format!("[Create]\nentity = \"{torch}\"\nparent = \"yard\"\n"),
                        format!(
                            "[SetProperty]\nentity = \"yard/well\"\ncomponent = \"Name\"\n\
                             path = \"0\"\nvalue = \"{name}\"\n"
                        ),
                    ],
                    selection: Some(vec![torch.parse().expect("an identity")]),
                }
            }
        }
    }
}

/// An editor of a yard's level.
struct Edited {
    host: Host,
    session: Session,
}

/// What an editor holds: its level's texts, how many steps are not saved, what is selected, and the
/// history.
#[derive(PartialEq)]
struct Held {
    texts: Vec<(AssetId, String)>,
    unwritten: usize,
    selection: Vec<PersistentId>,
    done: Vec<String>,
    undone: Vec<String>,
}

impl Edited {
    fn make(&mut self, request: Request) {
        self.session
            .handle(self.host.world_mut(), request, Some(Author::Person))
            .expect("made");
    }

    fn held(&mut self) -> Held {
        let texts = self.session.texts(self.host.world_mut());
        let editor = self.session.editor().expect("a level open");
        let labels = |step: crate::HistoryStep<'_>| step.label.to_owned();
        Held {
            texts,
            unwritten: editor.unwritten(),
            selection: editor.selection().to_vec(),
            done: editor.done().map(labels).collect(),
            undone: editor.undone().map(labels).collect(),
        }
    }
}

/// The editor of `yard`, once no other holds its journal: a system may let the lock of a program just
/// killed go a little after it.
fn open(yard: &Yard) -> Result<Edited, String> {
    let start = Instant::now();
    loop {
        match yard.start(&[]) {
            Ok((host, session)) => return Ok(Edited { host, session }),
            Err(why)
                if why.contains("another program holds")
                    && start.elapsed() < Duration::from_secs(5) =>
            {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(why) => return Err(why),
        }
    }
}

/// The editor run again as a program, killed as the test ends, however it does.
struct Killed(Child);

impl Drop for Killed {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Runs the editor of `yard` from the edit after `made`, waits for `answers` of them, then `time`, and
/// kills it: how many edits it said were made, in all.
fn run_and_kill(yard: &Path, seed: u64, made: usize, answers: u64, time: Duration) -> usize {
    let child = Command::new(std::env::current_exe().expect("the test's program"))
        .args(["session::killed::the_editor_to_kill", "--exact"])
        .args(["--ignored", "--nocapture", "--test-threads=1"])
        .env(EDITOR, format!("{seed}\n{made}\n{}", yard.display()))
        .stdout(Stdio::piped())
        .spawn()
        .expect("the editor runs");
    let mut child = Killed(child);
    let out = child.0.stdout.take().expect("its answers");
    let mut said = BufReader::new(out).lines().map_while(Result::ok);
    let mut last = made;
    let mut heard = |line: String| {
        // The harness says its own words around them.
        let number = line.strip_prefix("made ").map(str::parse);
        if let Some(Ok(number)) = number {
            last = number;
            return 1;
        }
        0
    };
    let mut count = 0;
    while count < answers {
        count += heard(said.next().expect("the editor edits until it is killed"));
    }
    std::thread::sleep(time);
    child.0.kill().expect("killed");
    child.0.wait().expect("ended");
    for line in said {
        heard(line);
    }
    last
}

#[test]
fn an_editor_killed_at_any_moment_loses_nothing_that_it_said_was_done() {
    let seed = std::env::var("SLIME_KILL_SEED")
        .map_or(SEED, |seed| seed.parse().expect("a seed is a number"));
    println!("SLIME_KILL_SEED={seed}");
    let (yard, reference) = (Yard::new("killed"), Yard::new("never killed"));
    let mut never_killed = open(&reference).expect("started");
    let (mut edits, mut drawn) = (Edits::new(seed), Drawn(seed ^ 0x9e37_79b9_7f4a_7c15));
    let mut before = never_killed.held();
    // How many edits the editor made, and how many of them the reference holds.
    let mut made = 0;
    let mut held = never_killed.held();
    for round in 0..ROUNDS {
        // One in four is killed as it starts, while it opens the level and its journal.
        let (answers, most) = match drawn.below(4) {
            0 => (0, 60_000),
            _ => (drawn.below(30), 4_000),
        };
        let time = Duration::from_micros(drawn.below(most));
        let said = run_and_kill(&yard.directory, seed, made, answers, time);
        let what = format!("round {round}: killed {time:?} after {answers} edits, {said} in all");
        // The edit under way may be made too, and not said.
        while edits.number <= said {
            before = held;
            never_killed.make(edits.next());
            held = never_killed.held();
        }
        let mut opened = open(&yard).unwrap_or_else(|why| kept(&yard, &what, &why));
        let now = opened.held();
        let same = |expected: &Held| {
            // With nothing to save, the selection and the history start anew; what was saved long before may leave it.
            now.texts == expected.texts
                && now.unwritten == expected.unwritten
                && (now.selection == expected.selection || now.unwritten == 0)
                && expected.done.ends_with(&now.done)
                && now.done.len() >= now.unwritten.min(expected.done.len())
                && (now.undone == expected.undone || now.undone.is_empty() && now.unwritten == 0)
        };
        made = match (same(&held), same(&before)) {
            (true, _) => said + 1,
            (_, true) => said,
            _ => kept(&yard, &what, "the level is not as it was left"),
        };
    }
}

/// Fails, `yard` left for whoever looks into it.
fn kept<T>(yard: &Yard, what: &str, why: &str) -> T {
    let aside = yard.directory.with_extension("failed");
    let _ = fs::remove_dir_all(&aside);
    let _ = fs::rename(&yard.directory, &aside);
    panic!("{what}: {why}; {} keeps the level", aside.display());
}

/// The editor that the test above kills, which its program is run again as; nothing otherwise.
#[test]
#[ignore = "run by an_editor_killed_at_any_moment_loses_nothing_that_it_said_was_done"]
fn the_editor_to_kill() {
    let Ok(told) = std::env::var(EDITOR) else {
        return;
    };
    let mut told = told.splitn(3, '\n');
    let mut number = || told.next().and_then(|word| word.parse::<u64>().ok());
    let (seed, made) = (number().expect("a seed"), number().expect("a number"));
    let directory = PathBuf::from(told.next().expect("a directory"));
    // The yard is the test's, which removes it.
    let yard = std::mem::ManuallyDrop::new(Yard { directory });
    let mut edited = open(&yard).expect("started");
    let mut edits = Edits::new(seed);
    for _ in 0..made {
        edits.next();
    }
    let mut out = std::io::stdout();
    loop {
        edited.make(edits.next());
        // Nobody listens any more: the test ended.
        if writeln!(out, "made {}", edits.number)
            .and_then(|()| out.flush())
            .is_err()
        {
            return;
        }
    }
}
