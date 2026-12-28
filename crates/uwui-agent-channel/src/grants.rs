//! The grants that the person gives agents by *Always allow this agent*: kept hashed by the program,
//! kept whole by the tool, each in a document of uwui's
//! (`docs/adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md`).
//!
//! Both are KDL, their first node their version, each grant a node `grant`. A document without the
//! node reads as version 1; one of a later version is refused, naming both, and never written over;
//! one of an earlier version is read, and written at the reader's version at its next change. The
//! program's is at version 2, whose grants each hold a level: one of version 1 lets its agent look
//! (`docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md`).
//! Each change reads the document again under a lock of its own, a file beside it, so that two runs
//! that share it never write back each other's old grants; it is written whole or not at all: a
//! file beside it, of mode 0600 on Unix, synced, renamed over it, its folder synced.

use std::fmt::Write as _;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use uwui_agent::{Level, Named};

use crate::token::Token;

/// The version of the document of a program's grants ([`Grants`]) that this crate writes; it reads
/// those before it.
pub const GRANTS_VERSION: u32 = 2;

/// The version of the document of a tool's grants ([`Keys`]) that this crate writes.
pub const KEYS_VERSION: u32 = 1;

/// The most grants that a document keeps: past it, the oldest is forgotten as a new one comes.
pub const MAX_GRANTS: usize = 256;

/// The most bytes of a grants' document that is read: a larger one is refused. As many as uwui's
/// reader of KDL takes, which [`MAX_GRANTS`] of long names and paths never reach.
const MAX_DOCUMENT: u64 = 16 << 20;

/// The grants that a program keeps, each as the hash of its secret by BLAKE3, with the executable
/// that the system named as the person gave it, the agent and its client as they named themselves,
/// and the level at which it lets the agent in. A hello whose secret hashes to one of them, from
/// that executable and under those names, is welcomed without a prompt ([`Grants::proves`]).
///
/// It is read from its file as it opens ([`Grants::open`]), and again at each change, which
/// another run of the program may have made meanwhile. A change that could not be written holds for
/// the run, and is written with the next.
#[derive(Debug, Default)]
pub struct Grants {
    /// Where they are kept; none for grants of the run alone.
    path: Option<PathBuf>,
    granted: Vec<Granted>,
    /// The changes made since the file was last written, that could not be.
    unwritten: Vec<Change>,
    /// The hashes of the grants of agents that the person detached since, which let no one in for
    /// the rest of the run ([`Grants::set_aside`]).
    set_aside: Vec<[u8; 32]>,
}

/// A change of the person's to the grants that a program keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Change {
    /// Kept, in place of one of the same agent, client and executable.
    Keep(Granted),
    /// Every grant of this agent and client forgotten.
    Forget(String, String),
    /// Every grant of this agent and client lets it look alone.
    Lower(String, String),
}

impl Change {
    fn apply(&self, list: &mut Vec<Granted>) {
        match self {
            Self::Keep(granted) => {
                list.retain(|each| {
                    !each.is_of(&granted.agent, &granted.client)
                        || each.executable != granted.executable
                });
                if list.len() >= MAX_GRANTS {
                    list.remove(0);
                }
                list.push(granted.clone());
            }
            Self::Forget(agent, client) => list.retain(|each| !each.is_of(agent, client)),
            Self::Lower(agent, client) => {
                for each in list.iter_mut().filter(|each| each.is_of(agent, client)) {
                    each.level = Level::Look.to_string();
                }
            }
        }
    }
}

/// A grant that a program keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Granted {
    /// The hash of its secret, by BLAKE3.
    hash: [u8; 32],
    /// The executable that the system named as the person gave it.
    pub executable: String,
    /// The agent, as it named itself.
    pub agent: String,
    /// Its client, as it named itself.
    pub client: String,
    /// The word of its level, as the document holds it: one that this version does not know is
    /// kept, and written back as it was.
    level: String,
}

impl Granted {
    /// The level at which it lets its agent in: to act where the person chose so, to look
    /// otherwise, the word of a later version's level included.
    pub fn level(&self) -> Level {
        match Level::from_word(&self.level) {
            Some(Level::Act) => Level::Act,
            _ => Level::Look,
        }
    }

    /// Whether it was given to the agent and the client of these names.
    fn is_of(&self, agent: &str, client: &str) -> bool {
        self.agent == agent && self.client == client
    }
}

impl Grants {
    /// Grants kept for the run alone, written nowhere: a program that has no state directory, or
    /// whose grants' file cannot be read.
    pub fn for_the_run() -> Self {
        Self::default()
    }

    /// The grants kept at `path`, none where no file lies there yet; written back there at each
    /// change.
    ///
    /// # Errors
    ///
    /// When the file cannot be read, past 16 MiB, or is not a grants' document of a version that
    /// this crate reads, `InvalidData`, saying why: the caller keeps the run's grants alone then
    /// ([`Grants::for_the_run`]), and the file is left as it is.
    pub fn open(path: PathBuf) -> io::Result<Self> {
        let granted = read_list(&path, program_grants)?;
        Ok(Self {
            path: Some(path),
            granted,
            ..Self::default()
        })
    }

    /// The grant that `secret` proves, given by `agent`, carried by `client`, their versions aside,
    /// in a process whose executable the system names `executable`: its hash compared with each
    /// grant's in a time that does not depend on where they differ. None for a secret that is not a
    /// grant's, a grant given to other names or another executable, or one set aside.
    pub fn proves(
        &self,
        secret: &str,
        executable: Option<&str>,
        agent: &Named,
        client: &Named,
    ) -> Option<&Granted> {
        let secret = secret.parse::<Token>().ok()?;
        let hash = blake3::hash(secret.to_string().as_bytes());
        let executable = executable?;
        self.granted
            .iter()
            .find(|granted| hash == blake3::Hash::from_bytes(granted.hash))
            .filter(|granted| granted.executable == executable)
            .filter(|granted| granted.is_of(&agent.name, &client.name))
            .filter(|granted| !self.set_aside.contains(&granted.hash))
    }

    /// Keeps `grant` for `agent` and `client` from `executable`, which lets the agent in at
    /// `level`, [`Level::Act`] at most, in place of one of theirs from that executable, forgetting
    /// the oldest past [`MAX_GRANTS`], and writes the grants back.
    ///
    /// # Errors
    ///
    /// When they cannot be read again or written: the grant is kept for the run still.
    pub fn grant(
        &mut self,
        grant: &Token,
        executable: &str,
        agent: &str,
        client: &str,
        level: Level,
    ) -> io::Result<()> {
        self.change(Change::Keep(Granted {
            hash: *blake3::hash(grant.to_string().as_bytes()).as_bytes(),
            executable: executable.to_owned(),
            agent: agent.to_owned(),
            client: client.to_owned(),
            level: level.min(Level::Act).to_string(),
        }))
    }

    /// Forgets every grant of `agent` and `client`, those that another run gave included, as the
    /// person asks from the mark, and writes the grants back.
    ///
    /// # Errors
    ///
    /// When they cannot be read again or written: they are forgotten for the run still.
    pub fn forget(&mut self, agent: &Named, client: &Named) -> io::Result<()> {
        self.change(Change::Forget(agent.name.clone(), client.name.clone()))
    }

    /// Lets no one in, for the rest of the run, by the grants that `agent` and `client` have now,
    /// those that another run gave included, as the person detaches that agent: they stay kept for
    /// later runs, and one given since lets it in.
    pub fn set_aside(&mut self, agent: &Named, client: &Named) {
        // One that cannot be read again is of no use to another run's grant either.
        let kept = self
            .path
            .as_deref()
            .and_then(|path| read_list(path, program_grants).ok())
            .unwrap_or_default();
        let theirs = kept
            .iter()
            .chain(&self.granted)
            .filter(|each| each.is_of(&agent.name, &client.name));
        for each in theirs {
            if !self.set_aside.contains(&each.hash) {
                self.set_aside.push(each.hash);
            }
        }
    }

    /// Lets look alone, from now on, whom each grant of `agent` and `client` lets in, those that
    /// another run gave included, and writes the grants back; nothing is written where each looks
    /// alone already.
    ///
    /// # Errors
    ///
    /// When they cannot be read again or written: the grants let look alone for the run still.
    pub fn lower(&mut self, agent: &Named, client: &Named) -> io::Result<()> {
        let look = Level::Look.to_string();
        let lowered = |each: &Granted| each.level != look && each.is_of(&agent.name, &client.name);
        let kept = match &self.path {
            Some(path) => read_list(path, program_grants),
            None => Ok(Vec::new()),
        };
        // One that cannot be read again is lowered for the run, and its error told by the change.
        if kept.is_ok_and(|kept| !kept.iter().chain(&self.granted).any(lowered)) {
            return Ok(());
        }
        self.change(Change::Lower(agent.name.clone(), client.name.clone()))
    }

    /// `granted` as it is kept now, its level the one that the person last lowered it to; none once
    /// the person forgot it, or it was set aside.
    pub fn kept(&self, granted: &Granted) -> Option<&Granted> {
        self.granted
            .iter()
            .find(|each| each.hash == granted.hash)
            .filter(|each| !self.set_aside.contains(&each.hash))
    }

    /// How many grants it keeps.
    pub fn len(&self) -> usize {
        self.granted.len()
    }

    /// Whether it keeps none.
    pub fn is_empty(&self) -> bool {
        self.granted.is_empty()
    }

    /// Makes `change` to the run's grants and, after those that could not be written before it, to
    /// those that the file holds now.
    fn change(&mut self, change: Change) -> io::Result<()> {
        change.apply(&mut self.granted);
        let Some(path) = &self.path else {
            return Ok(());
        };
        self.unwritten.retain(|each| *each != change);
        self.unwritten.push(change);
        let unwritten = &self.unwritten;
        self.granted = changed(path, program_grants, program_text, |list| {
            for change in unwritten {
                change.apply(list);
            }
        })?;
        self.unwritten.clear();
        Ok(())
    }
}

/// The program's grants that `text` holds.
fn program_grants(text: &str) -> io::Result<Vec<Granted>> {
    read_grants(
        text,
        "the program's grants",
        GRANTS_VERSION,
        &["executable", "agent", "client"],
        Some(("level", &Level::Look.to_string())),
    )?
    .into_iter()
    .map(|fields| {
        let [hash, executable, agent, client, level] = <[String; 5]>::try_from(fields)
            .map_err(|_| invalid("the program's grants: a grant of other fields"))?;
        Ok(Granted {
            hash: hash_of_text(&hash)?,
            executable,
            agent,
            client,
            level,
        })
    })
    .collect()
}

/// The document of the program's grants `list`.
fn program_text(list: &[Granted]) -> String {
    let mut text = format!("version {GRANTS_VERSION}\n");
    for granted in list {
        let hash = blake3::Hash::from_bytes(granted.hash).to_hex();
        write_grant(
            &mut text,
            &hash,
            &[
                ("executable", &granted.executable),
                ("agent", &granted.agent),
                ("client", &granted.client),
                ("level", &granted.level),
            ],
        );
    }
    text
}

/// The grants that a tool keeps, each whole, as it gives it in its hello: for a program, as its
/// socket or pipe names it ([`Found::program`](crate::Found::program)), and an agent, as it names
/// itself.
#[derive(Debug)]
pub struct Keys {
    path: PathBuf,
    keys: Vec<Key>,
}

#[derive(Clone, Debug)]
struct Key {
    program: String,
    agent: String,
    grant: Token,
}

impl Keys {
    /// The grants kept at `path`, none where no file lies there yet; written back there at each
    /// change, of mode 0600 on Unix.
    ///
    /// # Errors
    ///
    /// As [`Grants::open`].
    pub fn open(path: PathBuf) -> io::Result<Self> {
        let keys = read_list(&path, tool_keys)?;
        Ok(Self { path, keys })
    }

    /// The grant kept for `agent` on `program`, if one is.
    pub fn grant(&self, program: &str, agent: &str) -> Option<&Token> {
        self.keys
            .iter()
            .find(|key| key.program == program && key.agent == agent)
            .map(|key| &key.grant)
    }

    /// Keeps `grant` for `agent` on `program`, in place of one kept before, forgetting the oldest
    /// past [`MAX_GRANTS`], and writes the grants back.
    ///
    /// # Errors
    ///
    /// When they cannot be read again or written: the grant is kept for the run still.
    pub fn keep(&mut self, program: &str, agent: &str, grant: Token) -> io::Result<()> {
        let key = Key {
            program: program.to_owned(),
            agent: agent.to_owned(),
            grant,
        };
        let change = |keys: &mut Vec<Key>| {
            keys.retain(|each| each.program != key.program || each.agent != key.agent);
            if keys.len() >= MAX_GRANTS {
                keys.remove(0);
            }
            keys.push(key.clone());
        };
        change(&mut self.keys);
        self.keys = changed(&self.path, tool_keys, tool_text, change)?;
        Ok(())
    }
}

/// The tool's grants that `text` holds.
fn tool_keys(text: &str) -> io::Result<Vec<Key>> {
    let names = &["program", "agent"];
    read_grants(text, "the tool's grants", KEYS_VERSION, names, None)?
        .into_iter()
        .map(|fields| {
            let [grant, program, agent] = <[String; 3]>::try_from(fields)
                .map_err(|_| invalid("the tool's grants: a grant of other fields"))?;
            let grant = grant
                .parse()
                .map_err(|_| invalid("the tool's grants hold a grant that is not one"))?;
            Ok(Key {
                program,
                agent,
                grant,
            })
        })
        .collect()
}

/// The document of the tool's grants `keys`.
fn tool_text(keys: &[Key]) -> String {
    let mut text = format!("version {KEYS_VERSION}\n");
    for key in keys {
        write_grant(
            &mut text,
            &key.grant.to_string(),
            &[("program", &key.program), ("agent", &key.agent)],
        );
    }
    text
}

/// The list that the document at `path` holds, as `read` reads its text; empty where no file lies
/// there.
fn read_list<T>(path: &Path, read: fn(&str) -> io::Result<Vec<T>>) -> io::Result<Vec<T>> {
    match read_document(path)? {
        None => Ok(Vec::new()),
        Some(text) => read(&text),
    }
}

/// Makes `change` to the list that the document at `path` holds now, read again by `read` under
/// the document's lock, writes it as `text` writes it, and gives it: two runs that share the
/// document never write back each other's old list.
fn changed<T>(
    path: &Path,
    read: fn(&str) -> io::Result<Vec<T>>,
    text: fn(&[T]) -> String,
    change: impl Fn(&mut Vec<T>),
) -> io::Result<Vec<T>> {
    let _lock = locked_document(path)?;
    let mut list = read_list(path, read)?;
    change(&mut list);
    write_whole(path, &text(&list))?;
    Ok(list)
}

/// How long a change waits for another run that holds the document's lock: longer than a write
/// takes, short enough for the thread that draws, on which the person's decisions are written.
const LOCK_PATIENCE: Duration = Duration::from_secs(1);

/// The lock of the document at `path`, a file beside it, `<name>.lock`, held until the file given
/// is dropped; its folder made if it is not. An error, `TimedOut`, where another run holds it past
/// [`LOCK_PATIENCE`], as one suspended.
fn locked_document(path: &Path) -> io::Result<fs::File> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut name = path.as_os_str().to_owned();
    name.push(".lock");
    let file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(PathBuf::from(name))?;
    let until = Instant::now() + LOCK_PATIENCE;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(fs::TryLockError::WouldBlock) if Instant::now() < until => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(fs::TryLockError::WouldBlock) => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "another run of the program holds the lock of its grants",
                ));
            }
            Err(fs::TryLockError::Error(error)) => return Err(error),
        }
    }
}

fn invalid(why: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.into())
}

/// The text at `path`, none where no file lies there.
fn read_document(path: &Path) -> io::Result<Option<String>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut text = String::new();
    io::Read::read_to_string(&mut io::Read::take(&file, MAX_DOCUMENT + 1), &mut text)?;
    if text.len() as u64 > MAX_DOCUMENT {
        return Err(invalid(format!(
            "{} holds more than {MAX_DOCUMENT} bytes",
            path.display()
        )));
    }
    Ok(Some(text))
}

/// The grants of `text`, a document of `what` whose last version is `latest`: each its argument,
/// then its properties `names`, in their order, then the one that `last` names, or the value that
/// `last` gives where the grant has none, as one of a version before that property; refused when
/// its version is later, or a node is not a grant written so.
fn read_grants(
    text: &str,
    what: &str,
    latest: u32,
    names: &[&str],
    last: Option<(&str, &str)>,
) -> io::Result<Vec<Vec<String>>> {
    let document = uwui_kdl::read(text).map_err(|error| invalid(format!("{what}: {error}")))?;
    let mut grants = Vec::new();
    for (at, node) in document.nodes().enumerate() {
        let name = node.name().text();
        if name == "version" {
            let version = node
                .arguments()
                .next()
                .and_then(|entry| match entry.value() {
                    uwui_kdl::Value::Number(number) => number.to_i64(),
                    _ => None,
                });
            match version {
                _ if at != 0 => return Err(invalid(format!("{what}: `version` comes first"))),
                Some(version) if (1..=i64::from(latest)).contains(&version) => continue,
                Some(version) if version > i64::from(latest) => {
                    return Err(invalid(format!(
                        "{what} are of version {version}, and this program reads version \
                         {latest}: a later program wrote them"
                    )));
                }
                _ => return Err(invalid(format!("{what}: `version` is not a version"))),
            }
        }
        if name != "grant" {
            return Err(invalid(format!("{what}: a node `{name}` is not a grant")));
        }
        let mut fields = Vec::with_capacity(names.len() + 1);
        fields.push(match node.arguments().next().map(|entry| entry.value()) {
            Some(uwui_kdl::Value::String(text)) => text.text().into_owned(),
            _ => return Err(invalid(format!("{what}: a grant without its secret"))),
        });
        for property in names {
            fields.push(match node.property(property) {
                Some(uwui_kdl::Value::String(text)) => text.text().into_owned(),
                _ => return Err(invalid(format!("{what}: a grant without its {property}"))),
            });
        }
        if let Some((name, absent)) = last {
            fields.push(match node.property(name) {
                Some(uwui_kdl::Value::String(text)) => text.text().into_owned(),
                None => absent.to_owned(),
                _ => {
                    return Err(invalid(format!(
                        "{what}: a grant whose {name} is not a word"
                    )));
                }
            });
        }
        grants.push(fields);
    }
    Ok(grants)
}

/// Writes a node `grant` of `secret` and `properties` on its own line.
fn write_grant(text: &mut String, secret: &str, properties: &[(&str, &str)]) {
    text.push_str("grant ");
    uwui_kdl::write_string(text, secret);
    for (name, value) in properties {
        // Writing to a `String` cannot fail.
        let _ = write!(text, " {name}=");
        uwui_kdl::write_string(text, value);
    }
    text.push('\n');
}

/// The hash that `text`, 64 hexadecimal digits, writes.
fn hash_of_text(text: &str) -> io::Result<[u8; 32]> {
    blake3::Hash::from_hex(text)
        .map(|hash| *hash.as_bytes())
        .map_err(|_| invalid("the program's grants hold a hash that is not one"))
}

/// Writes `text` at `path` whole or not at all: a file beside it, named after the process and a
/// count of its own, of mode 0600 on Unix, synced, then renamed over it, and on Unix the folder
/// synced, so that the rename outlasts a power cut. Its folder is made if it is not.
fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut beside = path.as_os_str().to_owned();
    beside.push(format!(
        ".{}-{}.new",
        std::process::id(),
        WRITES.fetch_add(1, Ordering::Relaxed)
    ));
    let beside = PathBuf::from(beside);
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = options.open(&beside).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()
    });
    let renamed = written.and_then(|()| fs::rename(&beside, path));
    if renamed.is_err() {
        let _ = fs::remove_file(&beside);
    }
    renamed?;
    // The file is written: a folder that cannot be synced only leaves the rename to the system's
    // own time, which the log says.
    #[cfg(unix)]
    if let Some(folder) = path.parent() {
        let folder = if folder.as_os_str().is_empty() {
            Path::new(".")
        } else {
            folder
        };
        if let Err(error) = fs::File::open(folder).and_then(|folder| folder.sync_all()) {
            tracing::warn!(%error, "the grants' folder is not synced");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
