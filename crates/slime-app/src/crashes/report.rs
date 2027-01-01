//! A crash's report: a text that a person reads whole before giving it to anyone.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use super::folder::{self, Facts};

/// The lines of the log that a report holds, the last ones.
const LOG_LINES: usize = 200;

/// How the run of `facts` ended, in a sentence's end.
pub(super) fn ending(facts: &Facts) -> String {
    if let Some(after) = facts.panicked {
        format!("ended by a panic, after {after} s")
    } else if let Some(caught) = &facts.caught {
        format!("ended by a crash, after {} s", caught.after)
    } else if let Some(after) = facts.insisted {
        format!("was ended at once by a second termination signal, after {after} s")
    } else {
        "ended without a word".to_owned()
    }
}

/// The report of the run of `facts`, whose folder is `path`, the person's folder and name left out.
pub(super) fn text(facts: &Facts, path: &Path) -> String {
    let known = |fact: &Option<String>| fact.clone().unwrap_or_else(|| "unknown".to_owned());
    let mut text = format!(
        "SlimeEngine crash report 1\n\
         \n\
         Nothing sent it: it is on this machine alone. Read it before you give it to anyone: the \
         log's lines and\nthe panics may name your files. Your home folder is written ~, your name \
         <user>.\n\
         \n\
         program: {}\n\
         engine: {}\n\
         executable: {}\n\
         system: {}\n\
         GPU: {}\n\
         started: {}\n\
         end: the run {}\n",
        known(&facts.program),
        known(&facts.engine),
        known(&facts.executable),
        known(&facts.system),
        facts.gpu.as_deref().unwrap_or("none opened"),
        facts.started.map_or_else(|| "unknown".to_owned(), shown),
        ending(facts),
    );
    if facts.lasted().is_none() {
        let _ = write!(
            text,
            "\nThe program was killed, crashed outside its own checks, ran out of memory, or the \
             machine stopped.\n{SYSTEMS_REPORT}\n"
        );
    }
    if let Some(caught) = &facts.caught {
        let _ = write!(text, "\n{}{SYSTEMS_REPORT}\n", caught.text());
    }
    let panics = folder::panics(path);
    // Without one at its end, those that the run went on after.
    let title = match facts.panicked {
        Some(_) => "panics, the last ended the run",
        None => "panics, which did not end the run by themselves",
    };
    if !panics.is_empty() {
        let _ = write!(text, "\n{title}:\n");
    }
    for panic in panics {
        let _ = write!(text, "\n{}\n", panic.trim_end());
    }
    let log = folder::last_lines(path, LOG_LINES);
    let _ = match log.as_str() {
        "" => write!(text, "\nlog: none kept\n"),
        log => write!(
            text,
            "\nlog, its last lines, each after the seconds since the start:\n{log}"
        ),
    };
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
    let user = std::env::var_os(if cfg!(windows) { "USERNAME" } else { "USER" });
    let user = user.map(|user| user.to_string_lossy().into_owned());
    // Where the home is a link, the system names the executable by where it leads.
    let real = home.as_ref().and_then(|home| fs::canonicalize(home).ok());
    let homes = [real, home.map(PathBuf::from)].into_iter().flatten();
    let homes = homes.map(|home| home.display().to_string());
    // As the system gives it first: what a person writes is within it.
    let homes: Vec<String> = homes
        .flat_map(|home| [home.clone(), plain(&home)])
        .collect();
    without_the_person(&text, &homes, user.as_deref())
}

/// Where the system may keep a report of its own of a program that crashed.
const SYSTEMS_REPORT: &str = if cfg!(target_os = "linux") {
    "The system may know more: `coredumpctl list` shows its own reports, where systemd keeps them."
} else if cfg!(windows) {
    "The system may know more: the Event Viewer's Application log holds its own reports."
} else {
    "The system may know more, in its own reports."
};

/// `path` as a person writes it, without what Windows puts before one whose links it followed.
fn plain(path: &str) -> String {
    match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_owned(),
    }
}

/// `text`, the home folder, by each of its paths `homes`, written `~`, and a folder of the name of
/// `user`, as where a disk is mounted, `<user>`. A path is also found with its `\` doubled, as
/// Rust's debug form writes them, or written `/`, which Windows takes too, and there whatever the
/// case of its letters, those of ASCII alone.
fn without_the_person(text: &str, homes: &[String], user: Option<&str>) -> String {
    let mut text = text.to_owned();
    let homes = homes
        .iter()
        .map(|home| home.trim_end_matches(['/', '\\']))
        .filter(|home| !home.is_empty());
    for home in homes {
        for written in [
            home.replace('\\', "\\\\"),
            home.replace('\\', "/"),
            home.to_owned(),
        ] {
            text = replace_whole(&text, &written, "~", |_| true);
        }
    }
    if let Some(user) = user.filter(|user| !user.is_empty()) {
        text = replace_whole(&text, user, "<user>", |before| {
            before.ends_with(['/', '\\'])
        });
    }
    text
}

/// `text` with each `name` that a longer name does not hold, and that `allowed` lets go by what is
/// before it, replaced by `by`.
fn replace_whole(text: &str, name: &str, by: &str, allowed: impl Fn(&str) -> bool) -> String {
    let mut replaced = String::with_capacity(text.len());
    let mut from = 0;
    // Of the same length, so that each place in one is the same in the other.
    let (searched, wanted) = if cfg!(windows) {
        (text.to_ascii_lowercase(), name.to_ascii_lowercase())
    } else {
        (text.to_owned(), name.to_owned())
    };
    for (at, _) in searched.match_indices(&wanted) {
        // A dot goes on the name, but for the one that ends a sentence.
        let after = text[at + name.len()..].trim_start_matches('.');
        let goes_on = after.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '-' | '_'));
        if !goes_on && allowed(&text[..at]) {
            replaced.push_str(&text[from..at]);
            replaced.push_str(by);
            from = at + name.len();
        }
    }
    replaced.push_str(&text[from..]);
    replaced
}

/// The date and time in UTC of `seconds` since the Unix epoch: year, month, day, hour, minute, second.
fn utc(seconds: u64) -> [u64; 6] {
    // Howard Hinnant's `civil_from_days`, on days since 1970-01-01, which are never negative here.
    let z = seconds / 86_400 + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    let time = seconds % 86_400;
    [year, month, day, time / 3_600, time / 60 % 60, time % 60]
}

/// `seconds` since the Unix epoch in a file's name, which sorts as its time: `20261118T143005Z`.
pub(super) fn stamp(seconds: u64) -> String {
    let [year, month, day, hour, minute, second] = utc(seconds);
    format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}Z")
}

/// `seconds` since the Unix epoch as a person reads it: `2026-11-18 14:30:05 UTC`.
pub(super) fn shown(seconds: u64) -> String {
    let [year, month, day, hour, minute, second] = utc(seconds);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC")
}

/// The operating system, its version where it says it, and the processor's architecture.
pub(super) fn system() -> String {
    let mut system = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    if cfg!(target_os = "linux") {
        let release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
        let name = release
            .lines()
            .find_map(|line| line.strip_prefix("PRETTY_NAME="));
        if let Some(name) = name {
            let _ = write!(system, ", {}", name.trim_matches('"'));
        }
        if let Ok(kernel) = std::fs::read_to_string("/proc/sys/kernel/osrelease") {
            let _ = write!(system, ", kernel {}", kernel.trim());
        }
    }
    system
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_persons_folder_and_name_are_left_out_and_no_other_word() {
        let hidden =
            |text, home: &str, user| without_the_person(text, &[home.to_owned()], Some(user));
        assert_eq!(
            hidden(
                "/home/ann/a.scene /home/anna/b /run/media/ann/disk/c \"/home/ann\" an annex",
                "/home/ann/",
                "ann"
            ),
            "~/a.scene /home/anna/b /run/media/<user>/disk/c \"~\" an annex"
        );
        assert_eq!(
            hidden("in /home/ann. /home/ann.old", "/home/ann", "ann"),
            "in ~. /home/ann.old"
        );
        assert_eq!(
            hidden(
                r#"C:\Users\Ann\a "C:\\Users\\Ann\\b" C:/Users/Ann/c D:\Ann\d"#,
                r"C:\Users\Ann",
                "Ann"
            ),
            r#"~\a "~\\b" ~/c D:\<user>\d"#
        );
        #[cfg(windows)]
        assert_eq!(hidden(r"c:\users\ann\É", r"C:\Users\Ann", "Ann"), r"~\É");
        // An environment that names neither changes nothing, nor does a home at the root.
        assert_eq!(without_the_person("/a/b", &[], None), "/a/b");
        assert_eq!(hidden("/a/b", "/", ""), "/a/b");
    }

    #[test]
    fn a_path_whose_links_were_followed_is_written_as_a_person_does() {
        assert_eq!(plain(r"\\?\D:\Real\Ann"), r"D:\Real\Ann");
        assert_eq!(plain(r"\\?\UNC\server\homes\ann"), r"\\server\homes\ann");
        assert_eq!(plain("/home/ann"), "/home/ann");
    }

    #[test]
    fn a_time_is_told_by_its_date() {
        assert_eq!(shown(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(stamp(951_782_400), "20000229T000000Z");
        assert_eq!(shown(1_798_761_599), "2026-12-31 23:59:59 UTC");
    }
}
