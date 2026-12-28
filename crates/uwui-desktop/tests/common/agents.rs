//! An agent that attaches to the `application` example, built with the feature `agents`, and what it
//! does there once the person allowed it: the steps that the tests of each platform share, the
//! person's clicks their own.

use std::process;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use uwui_agent::interface::{Action, Reply, Request};
use uwui_agent::{Fault, Named};
use uwui_agent_channel::{ChannelError, Client, Token, Uwui, UwuiReply};

/// Where the example's elements lie in its interface: its button *Agents*, the segment of the
/// prompt that lets an agent act, its button that allows the agent this time, and the mark's button
/// that detaches the first agent attached.
pub const LISTEN: &str = "main/window/bar/agents";
pub const ACT: &str = "agents-prompt/panel/texts/may/level/act";
pub const ALLOW_ONCE: &str = "agents-prompt/panel/buttons/allow-once";
pub const DETACH: &str = "agents-mark/panel/#1/detach";

/// How long what the example does for an agent may take.
const PATIENCE: Duration = Duration::from_secs(20);

/// An agent's connection, or why it has none, with the grant that the person gave.
type Attached = Result<(Client<Uwui>, Option<Token>), ChannelError>;

/// Reads a line of the example's command `where`: the element's middle in pixels of its window's
/// image, and whether it takes the person's input; none where no such element shows.
pub fn placed(line: &str) -> Option<([f64; 2], bool)> {
    let mut words = line.strip_prefix("at ")?.split(' ');
    let mut number = || words.next()?.parse::<f64>().ok();
    let at = [number()?, number()?];
    Some((at, words.next()? == "enabled"))
}

/// Asks `place`, which gives an element's place ([`placed`]), until the element takes the person's
/// input: where it lies.
pub fn enabled(what: &str, mut place: impl FnMut() -> Option<([f64; 2], bool)>) -> [f64; 2] {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let found = place();
        if let Some((at, true)) = found {
            return at;
        }
        assert!(
            Instant::now() < deadline,
            "{what} never took input: {found:?}"
        );
        thread::sleep(Duration::from_millis(100));
    }
}

/// Finds the program of the process `pid` among those that listen, as an agent's tool does, then
/// asks to attach to it on a thread of its own, which waits for the person.
pub fn attaching(pid: u32) -> JoinHandle<Attached> {
    let deadline = Instant::now() + PATIENCE;
    let found = loop {
        let listening = uwui_agent_channel::find().expect("the programs that listen");
        if let Some(found) = listening.into_iter().find(|found| found.process == pid) {
            break found;
        }
        assert!(Instant::now() < deadline, "the example never listened");
        thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(found.program, "application", "named after its executable");
    let named = Named::new(format!("a test's agent, {}", process::id()), "1");
    thread::spawn(move || Client::attach(&found.address, None, &named, &named, |_| {}))
}

/// What `client` answers `request`, as a reply of the interface's family.
fn ask(client: &Client<Uwui>, request: &Request) -> Result<Reply, Fault> {
    let request = request.clone().into();
    let answer = client.send(&request).expect("sent").wait_for(PATIENCE);
    interface(answer.expect("answered").0)
}

/// `reply`, which the interface's family gives.
fn interface(reply: Result<UwuiReply, Fault>) -> Result<Reply, Fault> {
    match reply? {
        UwuiReply::Interface(reply) => Ok(reply),
        other => panic!("another family's: {other:?}"),
    }
}

/// Presses the element at `path`.
fn press(client: &Client<Uwui>, path: &str) {
    let request = Request::Act {
        element: path.to_owned(),
        action: Action::Press,
    };
    let reply = ask(client, &request);
    assert!(matches!(reply, Ok(Reply::Done)), "{path}: {reply:?}");
}

/// Drives the example as the agent that the person allowed: finds its elements, none of the mark's
/// among them; presses *Agents*, which is the person's alone and does nothing; presses *Add*, whose row the example writes on `lines`; waits for the dialog that
/// *About* opens then closes it; and is refused a capture, which the host does not give yet.
pub fn drives(client: &Client<Uwui>, lines: &mpsc::Receiver<String>) {
    let every = Request::Elements {
        role: String::new(),
        name: String::new(),
        cursor: None,
        limit: None,
        bytes: None,
    };
    let Ok(Reply::Elements { elements, .. }) = ask(client, &every) else {
        panic!("no elements");
    };
    let paths: Vec<&str> = elements.iter().map(|each| each.path.as_str()).collect();
    assert!(paths.contains(&LISTEN), "{paths:?}");
    assert!(
        !paths.iter().any(|path| path.starts_with("agents-")),
        "the mark is the person's: {paths:?}"
    );

    // The example would write that it listens no longer before the row that it adds.
    press(client, LISTEN);
    press(client, "main/window/bar/add");
    let added = lines.recv_timeout(PATIENCE).expect("no row added");
    assert_eq!(added, "added Added 1");

    let dialog = Request::Wait {
        target: 0,
        role: "Dialog".to_owned(),
        name: "about".to_owned(),
        holding: Vec::new(),
        lacking: Vec::new(),
        absent: false,
        after: None,
        limit: None,
        bytes: None,
    };
    let waiting = client.send(&dialog.into()).expect("sent");
    press(client, "main/window/bar/about");
    let (reply, _) = waiting.wait_for(PATIENCE).expect("answered");
    let Ok(Reply::Waited { elements, .. }) = interface(reply.clone()) else {
        panic!("the dialog is not waited: {reply:?}");
    };
    assert_eq!(elements.len(), 1, "{elements:?}");
    press(client, "dialog/scrim/dialog/buttons/close");

    let capture = Request::CaptureElement {
        element: LISTEN.to_owned(),
    };
    let fault = ask(client, &capture).expect_err("no capture yet");
    assert_eq!(fault.code, Fault::REFUSED, "{fault:?}");
}

/// Waits until the program let `client` go, as the person asked of the mark.
pub fn detached(client: &Client<Uwui>) {
    let deadline = Instant::now() + PATIENCE;
    while !client.is_broken() {
        assert!(Instant::now() < deadline, "still attached");
        thread::sleep(Duration::from_millis(50));
    }
}
