//! The editor's journal: its entries written as text, read back, and read by pages
//! (`docs/adr/0134-the-editors-core.md`,
//! `docs/adr/0265-the-editors-journal-read-by-pages-its-number-drawn-by-the-journal-pages-of-whole-entries-on-the-editors-thread.md`).
//! [`Editor::keep_journal`](crate::Editor::keep_journal) says what each entry holds.

mod forced;
mod page;
mod whole;

use std::cell::{OnceCell, RefCell};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use slime_app::Waker;
use slime_assets::AssetId;
use slime_channel::page::{Listing, Page};
use slime_channel::{Agent, Author, Fault, Named};
use slime_files::HeldFile;
use slime_reflect::{ReflectError, Value};
use slime_serialize::{Composer, Document, Mode};
use slime_world::{PersistentId, World};

use crate::editor::Editor;
use crate::error::EditError;
use crate::level::Level;
use crate::signature::Signature;
use forced::Forcer;
pub(crate) use whole::{
    BroughtBack, LastSave, Whole, brought_back, first_entry, last_save, sealed, start_of_line,
    unwritten, unwritten_at_its_end, whole,
};
use whole::{after_the_start, sealed_each};

/// The list that a journal's cursors name, which has no filter.
const LISTING: Listing<'static> = Listing {
    list: "journal",
    filter: "",
};

/// The number that the next journal made in this process draws.
static NUMBERS: AtomicU64 = AtomicU64::new(1);

/// A journal being written, to a file that this editor holds, so that no other writes it.
pub(crate) struct Journal {
    /// What forces it to the disk, dropped first: the file is let go once all of it is there.
    forcer: Forcer,
    file: File,
    held: HeldFile,
    /// Its number in the process, which its cursors hold: one made anew, by
    /// [`Journal::open`], has another, which makes them stale.
    number: u64,
    /// The bytes of the file that it wrote in whole entries: a page reads no further.
    written: u64,
    /// Whether a write failed: it adds nothing more, as it lacks the step that the editor made, on
    /// which what it would add rests, and refuses its pages; the editor stops at its next update.
    torn: bool,
}

/// A page of a journal, as a tool reads it.
pub(crate) struct JournalPage {
    /// Its text.
    pub(crate) text: String,
    /// The cursor to the rest, while the journal goes on; none at its end.
    pub(crate) next: Option<String>,
    /// A cursor at the journal's end, when the page reaches it.
    pub(crate) end: Option<String>,
    /// Whether bytes that are not UTF-8 were replaced in it.
    pub(crate) lossy: bool,
}

impl Journal {
    /// The journal `text` going on in the file `held`, a new journal's first entry or a journal
    /// recovered: `text` is written there first, whole or not at all, unless the file holds it
    /// already, `there`, so that a crash meanwhile leaves no part of an entry. Later entries are appended,
    /// so that a file cut apart from the editor stays shorter than what the journal wrote, rather
    /// than holding zeros up to where the journal writes next.
    pub(crate) fn open(held: HeldFile, text: &str, there: bool) -> Result<Self, EditError> {
        let path = held.path();
        let failed = |error| EditError::JournalFile {
            path: path.to_owned(),
            error,
        };
        if !there {
            crate::level::write_whole(path, text.as_bytes()).map_err(failed)?;
        }
        let file = OpenOptions::new().append(true).open(path).map_err(failed)?;
        let journal = Self::over(file, held, text.len() as u64)?;
        // The run that a crash of the editor ended may not have forced its last entries.
        if there {
            journal.forcer.handed();
        }
        Ok(journal)
    }

    /// The journal that goes on in `file`, the file `held` opened, which holds `written` bytes.
    fn over(file: File, held: HeldFile, written: u64) -> Result<Self, EditError> {
        let forcer = file
            .try_clone()
            .and_then(|file| Forcer::new(move || file.sync_data()))
            .map_err(|error| EditError::JournalFile {
                path: held.path().to_owned(),
                error,
            })?;
        Ok(Self {
            forcer,
            file,
            held,
            number: NUMBERS.fetch_add(1, Ordering::Relaxed),
            written,
            torn: false,
        })
    }

    /// The journal going on in a pipe, and what reads it.
    #[cfg(all(test, unix))]
    pub(crate) fn into_a_pipe(self) -> (Self, io::PipeReader) {
        let (reader, writer) = io::pipe().expect("a pipe");
        let file = File::from(std::os::fd::OwnedFd::from(writer));
        let journal = Self::over(file, self.held, self.written).expect("a journal");
        (journal, reader)
    }

    /// Adds `text`, entries whole, sealed ([`sealed`]), and hands it to the system at once: what a
    /// crash of the editor does not lose. It is forced to the disk right after, without waiting for
    /// it, so that a crash of the system loses what was done in the last instant alone. Once a write
    /// failed, what it left of its entry is cut, and the journal adds nothing more.
    pub(crate) fn add(&mut self, text: String) -> Result<(), EditError> {
        let path = self.held.path();
        if self.torn {
            return Err(EditError::Journal(format!(
                "{} lacks an entry that could not be written: nothing more is added",
                path.display()
            )));
        }
        let text = sealed(text);
        if let Err(error) = self
            .file
            .write_all(text.as_bytes())
            .and_then(|()| self.file.flush())
        {
            self.torn = true;
            // What the entry left of itself is cut, so that the journal reads up to the last one
            // that it holds whole: nothing is lost but the step that it could not take.
            let cut = OpenOptions::new().write(true).open(path);
            if let Err(error) = cut.and_then(|file| file.set_len(self.written)) {
                tracing::warn!(journal = %path.display(), %error, "part of an entry stays");
            }
            return Err(EditError::Journal(format!(
                "{} cannot be written: {error}",
                path.display()
            )));
        }
        self.written += text.len() as u64;
        self.forcer.handed();
        Ok(())
    }

    /// Why what it wrote may be lost, once the disk refused it: the editor stops, as for a write that
    /// failed.
    pub(crate) fn lost(&self) -> Option<String> {
        let why = self.forcer.failed()?;
        let path = self.held.path().display();
        Some(format!("{path} cannot be forced to the disk: {why}"))
    }

    /// Wakes `waker`'s run once [`Journal::lost`] says why.
    pub(crate) fn wakes(&self, waker: Waker) {
        self.forcer.wakes(waker);
    }

    /// Waits until all that the journal holds is on the disk: before a save, so that a crash
    /// of the system does not leave files that hold steps which the journal lost. Refused once a
    /// write failed: the files would hold the step that the journal lacks.
    pub(crate) fn sync(&self) -> Result<(), EditError> {
        let synced = if self.torn {
            Err(io::Error::other(
                "it lacks a step that could not be written there",
            ))
        } else {
            self.forcer.wait()
        };
        synced.map_err(|error| EditError::JournalFile {
            path: self.held.path().to_owned(),
            error,
        })
    }

    /// A page of the journal from `cursor`, none for its start, bounded by `page`'s bytes and
    /// by `time_up`, read from its file by seek: as `slime_channel::Edit::Journal` says.
    ///
    /// # Errors
    ///
    /// [`Fault::STALE`] for a cursor of another journal or process, or given while the file is
    /// shorter than what the journal wrote; [`Fault::BAD_PARAMS`] for a cursor that does not
    /// read, or whose place falls inside a character or past what the journal wrote;
    /// [`Fault::REFUSED`] when the file cannot be read, is shorter than what the journal wrote
    /// from its start, as no list again would help, or when a write failed ([`Journal::add`]).
    pub(crate) fn page(
        &self,
        cursor: Option<&str>,
        page: Page,
        time_up: &mut dyn FnMut() -> bool,
    ) -> Result<JournalPage, Fault> {
        self.whole()?;
        let start = match cursor {
            None => 0,
            Some(cursor) => self.place(cursor, page.program)?,
        };
        let path = self.held.path();
        let unread = |error: io::Error| {
            Fault::new(
                Fault::REFUSED,
                format!("the journal {} cannot be read: {error}", path.display()),
            )
        };
        let mut file = File::open(path).map_err(unread)?;
        let read = page::read(&mut file, start, self.written, page, time_up).map_err(|fault| {
            match (fault.code, cursor) {
                // Read from its start, the journal is still cut: a tool listing it again would
                // loop.
                (Fault::STALE, None) => Fault::new(
                    Fault::REFUSED,
                    format!("{}, and cannot be read by pages", fault.message),
                ),
                (Fault::STALE, Some(_)) => Fault::new(
                    Fault::STALE,
                    format!("{}: read the journal from its start", fault.message),
                ),
                _ => fault,
            }
        })?;
        let cursor = LISTING.cursor(page.program, self.number, &[read.end]);
        let (next, end) = if read.end < self.written {
            (Some(cursor), None)
        } else {
            (None, Some(cursor))
        };
        Ok(JournalPage {
            text: read.text,
            next,
            end,
            lossy: read.lossy,
        })
    }

    /// Whether `cursor`, given in the process numbered `program`, is at the journal's end, where a
    /// page that waits finds nothing yet: found without reading the file, so that a request that
    /// waits costs a cursor's parse each time it is asked again.
    ///
    /// # Errors
    ///
    /// As [`Journal::page`]'s, for a write that failed and a cursor that is not this journal's.
    pub(crate) fn at_end(&self, cursor: &str, program: u64) -> Result<bool, Fault> {
        self.whole()?;
        Ok(self.place(cursor, program)? == self.written)
    }

    /// Refuses every page once a write failed ([`Journal::add`]).
    fn whole(&self) -> Result<(), Fault> {
        if self.torn {
            return Err(Fault::new(
                Fault::REFUSED,
                format!(
                    "the journal {} could not be written whole, and the editor stops",
                    self.held.path().display()
                ),
            ));
        }
        Ok(())
    }

    /// The byte where the page that `cursor` asks starts, if it is this journal's.
    fn place(&self, cursor: &str, program: u64) -> Result<u64, Fault> {
        let bad = |why: &str| {
            Fault::new(
                Fault::BAD_PARAMS,
                format!("a cursor of the journal {why}: list it from its start"),
            )
        };
        let place = LISTING
            .place(cursor, program, self.number)
            .map_err(|fault| match fault.code {
                Fault::STALE => Fault::new(
                    Fault::STALE,
                    "the editor made its journal anew since this cursor was given, as it opened \
                     a level, or its program is another: read the journal from its start",
                ),
                _ => fault,
            })?;
        match place[..] {
            [at] if at <= self.written => Ok(at),
            [_] => Err(bad("past what the journal holds")),
            _ => Err(bad("that does not read")),
        }
    }
}

fn journal(error: ReflectError) -> EditError {
    EditError::Journal(error.to_string())
}

/// The first line of a journal, or of a copy, that names its format's version
/// ([`Editor::JOURNAL_VERSION`]).
pub(crate) fn version_line() -> String {
    format!("# journal {}\n", Editor::JOURNAL_VERSION)
}

/// The text of `bytes`, a journal's, up to its first byte that is not UTF-8, which a crash of the
/// system may leave: enough to read its version and its first entry.
pub(crate) fn readable(bytes: &[u8]) -> &str {
    match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => std::str::from_utf8(&bytes[..error.valid_up_to()])
            .expect("text up to its first byte that is not UTF-8"),
    }
}

/// The start of a journal of `level`: the line that names the journal's version, then the level's
/// entry, its key and its file by its whole path, and an entry for each of its files.
pub(crate) fn start(world: &World, level: &Level) -> Result<String, EditError> {
    let files = level.files.iter().map(|file| JournalFile {
        scene: Some(file.scene),
        path: level.path_of(&file.file),
        text: file.text.clone(),
    });
    start_with(
        world,
        &level.key,
        &level.whole.display().to_string(),
        &files.collect::<Vec<_>>(),
    )
}

/// The start of a journal of the level `key`, whose own file is `file`, as [`start`] writes it.
fn start_with(
    world: &World,
    key: &str,
    file: &str,
    files: &[JournalFile],
) -> Result<String, EditError> {
    let level = [("key", key), ("file", file)];
    let mut start = version_line() + &texts(world, "level", level)?;
    for file in files {
        start.push_str(&file_entry(world, file)?);
    }
    Ok(sealed(start))
}

/// The entry of a file of the level, which holds its whole text: refused where that text, its quotes
/// and its line breaks escaped, passes what is read of a document. The level could then not be opened
/// again with a journal.
pub(crate) fn file_entry(world: &World, file: &JournalFile) -> Result<String, EditError> {
    let scene = file.scene.map(|scene| scene.to_string());
    let scene = scene.as_deref().map(|scene| ("scene", scene));
    let rest = [("path", file.path.as_str()), ("text", file.text.as_str())];
    texts(world, "file", scene.into_iter().chain(rest))
}

/// The entry `name`, whose `keys` each hold a text.
fn texts<'t>(
    world: &World,
    name: &str,
    keys: impl IntoIterator<Item = (&'t str, &'t str)>,
) -> Result<String, EditError> {
    let mut composer = Composer::new(world.registry());
    for (key, value) in keys {
        let value = Value::Text(value.to_owned());
        composer.put(&[key], "String", &value).map_err(journal)?;
    }
    Ok(format!("# {name}\n{}", composer.finish().map_err(journal)?))
}

/// The entry of the level written back to its files, as they are now: the path of each and the
/// fingerprint of its text, by which the level played again takes the files' own texts; what is
/// selected; and how many things of the level they could not hold, `left_out`, when it is known.
/// None left out, a journal may start anew from there ([`last_save`]).
pub(crate) fn written(
    world: &World,
    level: &Level,
    left_out: Option<usize>,
    selection: &[PersistentId],
) -> Result<String, EditError> {
    let list = |texts: Vec<String>| Value::List(texts.into_iter().map(Value::Text).collect());
    let (paths, fingerprints) = level.fingerprints().unzip();
    let mut composer = Composer::new(world.registry());
    for (key, texts) in [
        ("files", list(paths)),
        ("fingerprints", list(fingerprints)),
        ("selection", identities(selection)),
    ] {
        composer
            .put(&[key], "Vec<String>", &texts)
            .map_err(journal)?;
    }
    if let Some(left_out) = left_out {
        composer
            .put(&["left_out"], "u64", &Value::UInt(left_out as u64))
            .map_err(journal)?;
    }
    Ok(format!(
        "# written\n{}",
        composer.finish().map_err(journal)?
    ))
}

/// The entries of a step: its label, its signature if it has one, which a copy has not, the
/// selection after it if it chose one, and the texts of its commands.
pub(crate) fn step(
    world: &World,
    by: Option<&Signature>,
    label: &str,
    selection: Option<&[PersistentId]>,
    commands: &[String],
) -> Result<String, EditError> {
    let mut composer = Composer::new(world.registry());
    composer
        .put(&["label"], "String", &Value::Text(label.to_owned()))
        .map_err(journal)?;
    if let Some(by) = by {
        sign(&mut composer, by)?;
    }
    if let Some(selection) = selection {
        composer
            .put(&["selection"], "Vec<String>", &identities(selection))
            .map_err(journal)?;
    }
    let mut text = format!("# do\n{}", composer.finish().map_err(journal)?);
    for command in commands {
        text.push_str("# command\n");
        text.push_str(command);
    }
    Ok(text)
}

/// The entry of a step undone or done again, `kind`, `undo` or `redo`, signed `by`.
pub(crate) fn moved(world: &World, kind: &str, by: &Signature) -> Result<String, EditError> {
    let mut composer = Composer::new(world.registry());
    sign(&mut composer, by)?;
    Ok(format!("# {kind}\n{}", composer.finish().map_err(journal)?))
}

/// The `author` of a signature: the person.
const PERSON: &str = "person";
/// The `author` of a signature: an agent.
const AGENT: &str = "agent";

/// The `author` of a signature: not known.
const UNKNOWN: &str = "unknown";

/// The keys of a signature, as [`sign`] writes them.
const SIGNATURE: [&str; 8] = [
    "at",
    "session",
    "agent",
    "agent_version",
    "client",
    "client_version",
    "executable",
    "author",
];

/// Writes `by` into an entry's document, as [`Editor::keep_journal`] says: its author last.
fn sign(composer: &mut Composer<'_>, by: &Signature) -> Result<(), EditError> {
    let mut put =
        |key: &str, ty: &str, value: Value| composer.put(&[key], ty, &value).map_err(journal);
    if let Some(at) = by.at {
        put("at", "u64", Value::UInt(at))?;
    }
    if let Some(agent) = by.agent() {
        put("session", "u64", Value::UInt(agent.session))?;
    }
    let mut text = |key: &str, text: &str| put(key, "String", Value::Text(text.to_owned()));
    if let Some(agent) = by.agent() {
        text("agent", &agent.agent.name)?;
        text("agent_version", &agent.agent.version)?;
        text("client", &agent.client.name)?;
        text("client_version", &agent.client.version)?;
        if let Some(executable) = &agent.executable {
            text("executable", executable)?;
        }
    }
    text(
        "author",
        match by.author {
            Some(Author::Person) => PERSON,
            Some(Author::Agent(_)) => AGENT,
            // Or a kind of author that the core gained, which this version's journal cannot name.
            Some(_) | None => UNKNOWN,
        },
    )
}

/// The signature that an entry's document holds, as [`sign`] writes it, or why it holds none that
/// reads: `read` gives the value of the type and the key given.
fn signature(
    read: impl Fn(&str, &str) -> Result<Option<Value>, String>,
) -> Result<Signature, String> {
    let at = match read("u64", "at")? {
        Some(Value::UInt(at)) => Some(at),
        _ => None,
    };
    let text = |key: &str| -> Result<Option<String>, String> {
        Ok(match read("String", key)? {
            Some(Value::Text(text)) => Some(text),
            _ => None,
        })
    };
    let author = match text("author")?.as_deref() {
        // Not signed, or cut by a crash.
        None => return Ok(Signature::UNKNOWN),
        Some(UNKNOWN) => None,
        Some(PERSON) => Some(Author::Person),
        Some(AGENT) => Some(Author::Agent(Agent {
            agent: Named::new(
                text("agent")?.ok_or("the agent has no `agent`, its name")?,
                text("agent_version")?.unwrap_or_default(),
            ),
            client: Named::new(
                text("client")?.unwrap_or_default(),
                text("client_version")?.unwrap_or_default(),
            ),
            executable: text("executable")?,
            session: match read("u64", "session")? {
                Some(Value::UInt(session)) => session,
                _ => 0,
            },
        })),
        Some(other) => {
            return Err(format!(
                "the author `{other}` is neither `{PERSON}`, `{AGENT}` nor `{UNKNOWN}`"
            ));
        }
    };
    Ok(Signature { author, at })
}

/// The entry of a selection made apart from a step.
pub(crate) fn select(world: &World, selection: &[PersistentId]) -> Result<String, EditError> {
    let mut composer = Composer::new(world.registry());
    composer
        .put(&["selection"], "Vec<String>", &identities(selection))
        .map_err(journal)?;
    Ok(format!("# select\n{}", composer.finish().map_err(journal)?))
}

fn identities(ids: &[PersistentId]) -> Value {
    Value::List(ids.iter().map(|id| Value::Text(id.to_string())).collect())
}

/// The key and the file of the level that `journal` is the journal of, as its first entry says;
/// `None` if it does not start with the level's entry, readable, whatever follows, or if its
/// version's line is written wrongly.
///
/// # Errors
///
/// [`EditError::LaterJournal`] for a journal of a later version, whose level this editor cannot
/// read.
pub(crate) fn level_of(
    world: &World,
    journal: &str,
) -> Result<Option<(String, String)>, EditError> {
    let start = match start_of(journal) {
        Ok(start) => start.at,
        Err(later @ EditError::LaterJournal { .. }) => return Err(later),
        Err(_) => return Ok(None),
    };
    let rest = &journal[start..];
    // The first entry alone, under the version that it is of.
    let end = start + end_of_first(rest);
    Ok(
        match entries(world, &journal[..end])
            .ok()
            .and_then(|entries| entries.into_iter().next())
        {
            Some((_, Entry::Level { key, file, .. })) => Some((key, file)),
            _ => None,
        },
    )
}

/// Where the entries of a journal start, and what is known of it before them.
struct Start {
    /// The byte where they start.
    at: usize,
    /// How many lines come before.
    lines: usize,
    /// The version of its format.
    version: u64,
}

/// Whether the journal of the level's file `kept`, as it names it, may be that of the level `whole`: it
/// is its own, or that file is no longer there, as after its folder was moved or renamed. A folder
/// that cannot be looked into says nothing.
pub(crate) fn may_be_of(kept: &str, whole: &Path) -> bool {
    kept == whole.display().to_string() || matches!(fs::exists(kept), Ok(false))
}

/// `journal`, whose entries this editor read, as a journal of this editor's version and of the level
/// `whole`: as it is if it is one, its last line ended; that of a file moved since, under its name now;
/// one of an earlier version, of the level whose asset ID is `scene`, under the version's line,
/// each text of the level in an entry of its own, the entries after it as they were, each sealed:
/// those of version 1 of unknown authors, as nothing in them says otherwise.
///
/// # Errors
///
/// As [`entries`].
pub(crate) fn of_this_version(
    world: &World,
    journal: &str,
    scene: AssetId,
    whole: &Path,
) -> Result<String, EditError> {
    let start = start_of(journal)?;
    let end = after_the_start(journal);
    let first = entries(world, &journal[..end])?.into_iter().next();
    let Some((
        _,
        Entry::Level {
            key,
            file,
            mut files,
        },
    )) = first
    else {
        return Err(EditError::Journal(
            "it does not start with the level's entry, `# level`".to_owned(),
        ));
    };
    let whole = whole.display().to_string();
    let now = start.version == Editor::JOURNAL_VERSION;
    let mut text = if now && file == whole {
        journal.to_owned()
    } else {
        for file in &mut files {
            file.scene.get_or_insert(scene);
        }
        // The entries after it name the files by their paths then, which those of the first give.
        let rest = &journal[end..];
        let start = start_with(world, &key, &whole, &files)?;
        start
            + &if now {
                rest.to_owned()
            } else {
                sealed_each(rest)
            }
    };
    if !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

/// Where the first entry of `entries` ends: at the line that names the next one.
fn end_of_first(entries: &str) -> usize {
    let next = entries.match_indices("\n# ").next();
    next.map_or(entries.len(), |(at, _)| at + 1)
}

/// Where the entries of `journal` start: past its first line when that line names the journal's
/// version, `# journal 4`; at its start when it names none, as a journal of version 1 may, written
/// before journals named their version
/// (`docs/adr/0297-one-crate-of-safe-files-and-the-editors-journal-versioned-built-by-s1.md`).
///
/// The version is a whole number from 1, alone on the line, read first: one above
/// [`Editor::JOURNAL_VERSION`] is a later version whatever else the line holds, so that a later
/// format may write more there.
///
/// # Errors
///
/// [`EditError::LaterJournal`] for a later version; [`EditError::Journal`] for a version that is
/// not a whole number from 1, or a line that holds more than its version.
fn start_of(journal: &str) -> Result<Start, EditError> {
    let unnamed = Start {
        at: 0,
        lines: 0,
        version: 1,
    };
    let first = journal.split_inclusive('\n').next().unwrap_or_default();
    let Some(words) = first.strip_prefix("# ").map(str::split_ascii_whitespace) else {
        return Ok(unnamed);
    };
    let mut words = words.peekable();
    if words.next() != Some("journal") {
        return Ok(unnamed);
    }
    let version = words
        .next()
        .filter(|word| word.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|word| word.parse::<u64>().ok())
        .filter(|version| *version >= 1);
    match version {
        Some(version) if version > Editor::JOURNAL_VERSION => {
            Err(EditError::LaterJournal { version })
        }
        Some(version) if words.peek().is_none() => Ok(Start {
            at: first.len(),
            lines: 1,
            version,
        }),
        _ => Err(EditError::Journal(format!(
            "line 1: `# journal` names the version of the journal's format, a whole number from 1, \
             alone: `# journal {}`",
            Editor::JOURNAL_VERSION
        ))),
    }
}

/// A file of the level as a journal starts.
#[derive(Clone, Debug)]
pub(crate) struct JournalFile {
    /// The asset ID of its scene; none for the level's own in a journal of version 1 or 2, which
    /// did not say it.
    pub(crate) scene: Option<AssetId>,
    /// Its path from the directory of the level's own, with `/`.
    pub(crate) path: String,
    pub(crate) text: String,
}

/// An entry of a journal read.
#[derive(Clone)]
pub(crate) enum Entry<'t> {
    /// The level, by its key, its own file, and all its files, its own first.
    Level {
        key: String,
        file: String,
        files: Vec<JournalFile>,
    },
    /// A step, its label, its signature, the selection after it if it chose one, and its commands'
    /// texts.
    Do {
        label: String,
        by: Signature,
        selection: Option<Vec<PersistentId>>,
        commands: Vec<&'t str>,
    },
    /// The last step done undone, as signed.
    Undo(Signature),
    /// The last step undone done again, as signed.
    Redo(Signature),
    /// A selection made apart from a step.
    Select(Vec<PersistentId>),
    /// The level written back to its files.
    Written(Mark),
}

/// What an entry of the level written says.
#[derive(Clone, Default)]
pub(crate) struct Mark {
    /// The path of each file, as [`JournalFile::path`], and the fingerprint of its text; none in a
    /// journal of version 1 or 2, which did not say them.
    pub(crate) files: Vec<(String, String)>,
    /// What was selected, which version 4 says.
    pub(crate) selection: Vec<PersistentId>,
    /// How many things of the level the files could not hold, where version 4 says it.
    pub(crate) left_out: Option<u64>,
}

/// The entries of `text`, a journal, each with the number of the line that names it, after the
/// line that names its version, if it has one (`start_of`); those of version 1 signed by an unknown
/// author.
///
/// # Errors
///
/// [`EditError::LaterJournal`] for a journal of a later version, of which nothing more is read;
/// [`EditError::Journal`] for text that is not a journal: a version written wrongly or out of the
/// first line, a line before the first entry, an entry of an unknown kind, a command out of a step,
/// a file out of the level's entry, a document that is not the entry's, or a signature whose author
/// is neither the person, an agent with a name, nor unknown.
pub(crate) fn entries<'t>(
    world: &World,
    text: &'t str,
) -> Result<Vec<(usize, Entry<'t>)>, EditError> {
    let wrong = |line: usize, why: &str| EditError::Journal(format!("line {line}: {why}"));
    let Start {
        at: start,
        lines: lines_before,
        version,
    } = start_of(text)?;
    // Each entry's kind, the line that names it, and the bounds of the text that follows it.
    let mut parts: Vec<(&str, usize, usize, usize)> = Vec::new();
    let mut offset = start;
    for (index, content) in text[start..].split_inclusive('\n').enumerate() {
        let line = lines_before + index + 1;
        if let Some(kind) = content.strip_prefix("# ") {
            if let Some(last) = parts.last_mut() {
                last.3 = offset;
            }
            parts.push((kind.trim(), line, offset + content.len(), text.len()));
        } else if parts.is_empty() && !content.trim().is_empty() {
            return Err(wrong(line, "a journal starts with an entry, `# level`"));
        }
        offset += content.len();
    }
    let mut entries: Vec<(usize, Entry<'t>)> = Vec::new();
    for (kind, line, start, end) in parts {
        let body = &text[start..end];
        // Parsed once, at the first value read: the body of a command is no such document.
        let document = OnceCell::new();
        let value = |ty: &str, key: &str| -> Result<Option<Value>, String> {
            let parse = || {
                Document::parse(world.registry(), body, Mode::Strict)
                    .map(RefCell::new)
                    .map_err(|error| error.to_string())
            };
            let document = document.get_or_init(parse).as_ref().map_err(Clone::clone)?;
            let read = document.borrow_mut().read(&[key], ty, None);
            read.map_err(|error| error.to_string())
        };
        let read = |ty: &str, key: &str| value(ty, key).map_err(|why| wrong(line, &why));
        let text_at = |key: &str| -> Result<Option<String>, EditError> {
            Ok(match read("String", key)? {
                Some(Value::Text(text)) => Some(text),
                _ => None,
            })
        };
        let selection = || -> Result<Option<Vec<PersistentId>>, EditError> {
            let Some(Value::List(ids)) = read("Vec<String>", "selection")? else {
                return Ok(None);
            };
            ids.iter()
                .map(|id| match id {
                    Value::Text(id) => id.parse().map_err(|error| wrong(line, &format!("{error}"))),
                    _ => Err(wrong(line, "a selection is a list of identities")),
                })
                .collect::<Result<_, _>>()
                .map(Some)
        };
        let signature = || -> Result<Signature, EditError> {
            if version > 1 {
                return signature(value).map_err(|why| wrong(line, &why));
            }
            // A signature that this version did not write: the journal of this editor's version
            // made from it would hold it as true.
            for key in SIGNATURE {
                if !matches!(value("String", key), Ok(None)) {
                    return Err(wrong(line, &format!("a step has no `{key}` in version 1")));
                }
            }
            Ok(Signature::UNKNOWN)
        };
        let entry = match kind {
            "command" => {
                let Some((_, Entry::Do { commands, .. })) = entries.last_mut() else {
                    return Err(wrong(line, "a command comes within a step, after `# do`"));
                };
                commands.push(body);
                continue;
            }
            "file" if version > 2 => {
                let Some((_, Entry::Level { files, .. })) = entries.last_mut() else {
                    return Err(wrong(line, "a file comes with the level, after `# level`"));
                };
                let missing = |key: &str| wrong(line, &format!("a file has no `{key}`"));
                let scene = text_at("scene")?.ok_or_else(|| missing("scene"))?;
                files.push(JournalFile {
                    scene: Some(
                        scene
                            .parse()
                            .map_err(|error| wrong(line, &format!("{error}")))?,
                    ),
                    path: text_at("path")?.ok_or_else(|| missing("path"))?,
                    text: text_at("text")?.ok_or_else(|| missing("text"))?,
                });
                continue;
            }
            // What ends what was written at once, which [`whole`] looks at.
            seal if version > 3 && seal.split(' ').next() == Some("end") => continue,
            "undo" | "redo" if version == 1 && !body.trim().is_empty() => {
                return Err(wrong(
                    line,
                    &format!("`# {kind}` holds nothing in version 1"),
                ));
            }
            "written" if version < 3 && !body.trim().is_empty() => {
                return Err(wrong(
                    line,
                    &format!("`# {kind}` holds nothing in version {version}"),
                ));
            }
            "undo" => Entry::Undo(signature()?),
            "redo" => Entry::Redo(signature()?),
            "written" => {
                let selection = if version > 3 { selection()? } else { None };
                let mark = mark(version, value, selection, end == text.len());
                Entry::Written(mark.map_err(|why| wrong(line, &why))?)
            }
            "level" => {
                let file =
                    text_at("file")?.ok_or_else(|| wrong(line, "the level has no `file`"))?;
                let files = if version > 2 {
                    Vec::new()
                } else {
                    let text = text_at("text")?;
                    vec![JournalFile {
                        scene: None,
                        path: name_of(&file),
                        text: text.ok_or_else(|| wrong(line, "the level has no `text`"))?,
                    }]
                };
                Entry::Level {
                    key: text_at("key")?.ok_or_else(|| wrong(line, "the level has no `key`"))?,
                    file,
                    files,
                }
            }
            "do" => Entry::Do {
                label: text_at("label")?.unwrap_or_default(),
                by: signature()?,
                selection: selection()?,
                commands: Vec::new(),
            },
            "select" => Entry::Select(selection()?.unwrap_or_default()),
            version if version.split_ascii_whitespace().next() == Some("journal") => {
                return Err(wrong(
                    line,
                    "`# journal` names the journal's version on its first line alone",
                ));
            }
            other => return Err(wrong(line, &format!("`# {other}` is not an entry"))),
        };
        entries.push((line, entry));
    }
    Ok(entries)
}

/// What a mark `# written` of a journal of the version `version` says, whose values `value` reads,
/// and which selects `selection`; `last` when the journal ends there.
fn mark(
    version: u64,
    value: impl Fn(&str, &str) -> Result<Option<Value>, String>,
    selection: Option<Vec<PersistentId>>,
    last: bool,
) -> Result<Mark, String> {
    let texts = |key: &str| -> Result<Vec<String>, String> {
        let Some(Value::List(texts)) = value("Vec<String>", key)? else {
            return Ok(Vec::new());
        };
        let texts = texts.into_iter().map(|text| match text {
            Value::Text(text) => Ok(text),
            _ => Err(format!("`{key}` is a list of texts")),
        });
        texts.collect()
    };
    let said = texts("files").and_then(|files| Ok((files, texts("fingerprints")?)));
    let files = match said {
        Ok((files, prints)) if files.len() == prints.len() => {
            files.into_iter().zip(prints).collect()
        }
        // A last mark that a crash of the system cut says all the same that the level was written:
        // version 3 could not tell it otherwise.
        _ if version == 3 && last => Vec::new(),
        Ok(_) => return Err("a file written has one fingerprint".to_owned()),
        Err(error) => return Err(error),
    };
    let left_out = match version > 3 {
        true => value("u64", "left_out")?,
        false => None,
    };
    Ok(Mark {
        files,
        selection: selection.unwrap_or_default(),
        left_out: match left_out {
            Some(Value::UInt(left_out)) => Some(left_out),
            _ => None,
        },
    })
}

/// The name of the file `path`.
fn name_of(path: &str) -> String {
    let name = Path::new(path).file_name();
    name.map_or_else(
        || path.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A write that fails leaves the journal torn: it adds nothing more, and refuses its pages,
    /// those that wait at its end with the others.
    #[test]
    fn a_journal_whose_write_failed_adds_nothing_more_and_refuses_its_pages() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-torn-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory");
        // A journal of one entry, whose handle then refuses every write, as a full disk would:
        // it was opened to read.
        let path = directory.join("journal");
        fs::write(&path, "# level\n").expect("its first entry");
        let held = HeldFile::hold(path.clone()).expect("held");
        let refusing = File::open(&path).expect("the journal, to read");
        let mut journal = Journal::over(refusing, held, 8).expect("a journal");
        let (page, end) = (
            Page::new(1, usize::MAX),
            LISTING.cursor(1, journal.number, &[8]),
        );
        assert_eq!(journal.at_end(&end, 1), Ok(true));
        assert!(journal.add("# do\n".to_owned()).is_err());
        assert!(journal.torn);
        // The disk takes writes again: still nothing more, after what may be part of an entry.
        journal.file = OpenOptions::new()
            .append(true)
            .open(&path)
            .expect("the journal");
        assert!(journal.add("# undo\n".to_owned()).is_err(), "nothing more");
        // A save would put in the level's files a step that the journal lacks.
        let error = journal.sync().expect_err("no save rests on it");
        assert!(matches!(error, EditError::JournalFile { .. }), "{error}");
        assert_eq!(fs::read_to_string(&path).expect("read"), "# level\n");
        let fault = journal
            .page(None, page, &mut || false)
            .err()
            .expect("refused");
        assert_eq!(fault.code, Fault::REFUSED, "{fault:?}");
        let fault = journal.at_end(&end, 1).expect_err("refused");
        assert_eq!(fault.code, Fault::REFUSED, "{fault:?}");
        fs::remove_dir_all(&directory).expect("removed");
    }

    /// The run that crashed may have left its last entries in the system's memory alone: a save waits
    /// for them too.
    #[test]
    fn a_journal_that_goes_on_is_forced_to_the_disk_with_what_it_held() {
        let directory =
            std::env::temp_dir().join(format!("slime-editor-goes-on-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).expect("a directory");
        let path = directory.join("journal");
        for (there, handed) in [(false, 0), (true, 1)] {
            let held = HeldFile::hold(path.clone()).expect("held");
            let mut journal = Journal::open(held, "# level\n", there).expect("open");
            assert_eq!(journal.forcer.count(), handed);
            journal.add("# do\n".to_owned()).expect("added");
            assert_eq!(journal.forcer.count(), handed + 1);
            journal.sync().expect("on the disk");
            assert_eq!(journal.lost(), None);
        }
        fs::remove_dir_all(&directory).expect("removed");
    }
}
