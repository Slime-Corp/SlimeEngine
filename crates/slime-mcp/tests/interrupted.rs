//! A server that the person or the system ends, by a signal, stops the cargo that it runs, which hears
//! no Ctrl+C in a group of its own, and what cargo started. A script stands in for cargo. A second
//! signal kills a game that hangs, which this test's own binary stands in for (`common/program.rs`).
#![cfg(unix)]

#[path = "common/program.rs"]
#[expect(dead_code, reason = "this test asks the program nothing")]
mod program;
#[path = "common/session.rs"]
#[expect(
    dead_code,
    reason = "this session reads no image and waits for few answers"
)]
mod session;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixListener;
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

/// The program, in the run that the server starts; nothing in a run of the tests.
#[test]
fn the_program_of_the_test() {
    program::run_if_started();
}

/// Whether every thread of `process` is stopped: the signal is sent before it takes hold.
#[cfg(target_os = "linux")]
fn stopped(process: Pid) -> bool {
    let threads = format!("/proc/{}/task", process.as_raw_nonzero());
    fs::read_dir(threads).expect("it runs").all(|thread| {
        let state = fs::read_to_string(thread.expect("a thread").path().join("stat"));
        state.is_ok_and(|state| state.contains(") T "))
    })
}

/// A program that says where it listens, as a game does, then never welcomes the server.
#[test]
fn a_server_ended_by_a_signal_kills_a_program_that_never_welcomes_it() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slime-mcp-never-welcomes");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("a directory of the test's own");
    // A socket's path is a hundred characters at most.
    let address = std::env::temp_dir().join(format!("silent-{}.sock", std::process::id()));
    let listener = UnixListener::bind(&address).expect("a place to listen");
    listener.set_nonblocking(true).expect("asked again");
    let number = directory.join("number");
    let script = format!(
        "echo '{}{}'; echo $$ > '{2}.part'; mv '{2}.part' '{2}'; exec sleep 600",
        slime_channel::ANNOUNCEMENT,
        address.display(),
        number.display()
    );
    let (mut session, mut server, _) = Session::start(&directory, "never-welcomes");
    let command = json!({ "command": ["sh", "-c", script], "timeout_seconds": 60 });
    session.send_tool("start_game", command);
    let mut connected = None;
    until("the server connects", || {
        connected = listener.accept().ok();
        connected.is_some()
    });
    until("its number", || number.exists());
    let _ = fs::remove_file(&address);
    let number = fs::read_to_string(&number).expect("read");
    let program = Pid::from_raw(number.trim().parse().expect("a number")).expect("a process");
    kill_process(Pid::from_child(&server), Signal::TERM).expect("sent");
    until("the program ends", || test_kill_process(program).is_err());
    // Killed as the server begins to end, before a second signal could end it: the connection, which
    // this test holds, keeps the server's start waiting.
    let status = server.try_wait().expect("its status");
    assert_eq!(status, None, "the program ends first");
    until("the server ends", || {
        server.try_wait().expect("its status").is_some()
    });
}

/// A signal repeated at once, as SIGHUP when a terminal closes, counts for one: the game is still given
/// time to end. A second one kills it: a game that hangs would run on for good.
#[cfg(target_os = "linux")]
#[test]
fn a_second_signal_kills_a_game_that_hangs() {
    let program = std::env::current_exe().expect("the test's program");
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut session, mut server, _) = Session::start(&workspace, "interrupted-twice");
    let (said, _) = session.tool(
        "start_game",
        json!({
            "command": [program, "--exact", "the_program_of_the_test", "--nocapture"],
            "timeout_seconds": 60,
        }),
    );
    let game = said[0]
        .split_once("runs as process ")
        .and_then(|(_, rest)| rest.split(',').next()?.parse().ok())
        .and_then(Pid::from_raw)
        .unwrap_or_else(|| panic!("no number: {said:?}"));
    kill_process(game, Signal::STOP).expect("sent");
    until("it hangs", || stopped(game));
    let ended = Pid::from_child(&server);
    kill_process(ended, Signal::HUP).expect("sent");
    std::thread::sleep(Duration::from_millis(50));
    kill_process(ended, Signal::HUP).expect("sent");
    std::thread::sleep(Duration::from_secs(2));
    let status = server.try_wait().expect("its status");
    assert_eq!(status, None, "it waits for the game to end");
    assert!(test_kill_process(game).is_ok(), "the game is given time");
    kill_process(ended, Signal::INT).expect("sent");
    until("the server ends", || {
        server.try_wait().expect("its status").is_some()
    });
    until("the game ends", || test_kill_process(game).is_err());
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
