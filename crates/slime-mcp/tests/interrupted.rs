//! A server that the person or the system ends, by a signal, stops the cargo that it runs, which hears
//! no Ctrl+C in a group of its own, and what cargo started. A script stands in for cargo.
#![cfg(unix)]

#[path = "common/session.rs"]
#[expect(dead_code, reason = "this session asks one tool, never answered")]
mod session;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process, test_kill_process};
use serde_json::json;

use session::{Session, server};

const PATIENCE: Duration = Duration::from_secs(60);

fn until(what: &str, mut met: impl FnMut() -> bool) {
    let end = Instant::now() + PATIENCE;
    while !met() {
        assert!(Instant::now() < end, "{what}: not within {PATIENCE:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_server_ended_by_a_signal_stops_its_cargo_and_what_it_started() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slime-mcp-interrupted");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("a directory of the test's own");
    let numbers = directory.join("numbers");
    let program = |name: &str, script: String| {
        let path = directory.join(name);
        fs::write(&path, format!("#!/bin/sh\n{script}\n")).expect("written");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("made a program");
        path
    };
    program(
        "cargo",
        format!(
            "sleep 600 &\necho $$ $! > '{0}.part'\nmv '{0}.part' '{0}'\nwait",
            numbers.display()
        ),
    );
    // The server itself, which finds that cargo first.
    let started = program(
        "server",
        format!(
            "PATH='{}':\"$PATH\" exec '{}'",
            directory.display(),
            server().display()
        ),
    );
    for signal in [Signal::INT, Signal::TERM] {
        let _ = fs::remove_file(&numbers);
        let (mut session, mut process, _) =
            Session::start_with(&started, &directory, "interrupted");
        session.send_tool("run_tests", json!({ "arguments": [] }));
        until("cargo runs", || numbers.exists());
        let numbers = fs::read_to_string(&numbers).expect("read");
        let running: Vec<Pid> = numbers
            .split_whitespace()
            .map(|number| Pid::from_raw(number.parse().expect("a number")).expect("a process"))
            .collect();
        assert_eq!(running.len(), 2, "{numbers}");
        kill_process(Pid::from_child(&process), signal).expect("sent");
        until("the server ends", || {
            process.try_wait().expect("its status").is_some()
        });
        until("cargo and its test end", || {
            running
                .iter()
                .all(|&process| test_kill_process(process).is_err())
        });
    }
}
