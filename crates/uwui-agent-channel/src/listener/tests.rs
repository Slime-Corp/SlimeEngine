use std::collections::VecDeque;
use std::io::Write;

use uwui_agent::{CORE_VERSION, Family, FromProgram, Hello, Message, Named, ToolSession, encode};

use uwui_agent::interface;

use super::*;
use crate::families::testing::{Edit, Event, Reply, Request, Test, Time};
use crate::wire::{MAX_BYTES, MAX_LINE};

type Listener = super::Listener<Test>;
type Incoming = super::Incoming<Test>;
type Connection = super::Connection<Test>;
type Client = crate::Client<Test>;
type Pending = crate::Pending<Test>;
type Notice = crate::Notice<Event>;

/// A connection to the program that listens at `address`.
fn connect(address: &Address) -> Stream {
    Stream::connect(address.as_str(), Duration::from_secs(5)).expect("listening")
}

fn agent() -> Named {
    Named::new("a test", "1")
}

fn client() -> Named {
    Named::new("uwui-agent-channel's tests", "")
}

/// A hello with `token`, of this version of the core, speaking every family.
fn hello(token: &Token) -> Hello {
    Hello {
        core: CORE_VERSION,
        agent: agent(),
        client: client(),
        secret: token.to_string(),
        families: Test::families(),
        limits: Limits {
            line: MAX_LINE,
            bytes: MAX_BYTES,
        },
    }
}

/// Reads the next message on `stream`, as a tool's session does.
fn read(stream: &mut Stream, session: &mut ToolSession) -> FromProgram {
    let mut reader = Reader::new(Limits {
        line: MAX_LINE,
        bytes: MAX_BYTES,
    });
    session
        .receive(receive(stream, &mut reader).expect("a message"))
        .expect("a message of the session")
}

/// Opens a connection to `address` and sends `line` as its first message: what answers.
fn first(address: &Address, line: &[u8]) -> FromProgram {
    let mut stream = connect(address);
    stream.write_all(line).expect("sent");
    let mut session = ToolSession::new();
    // The session reads the answer to its own hello, numbered 0.
    session
        .hello(&hello(&Token::generate().expect("random bits")))
        .expect("written");
    read(&mut stream, &mut session)
}

#[test]
fn a_connection_without_the_token_or_of_another_core_is_refused_with_a_reason() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let address = listener.address();
    let refused = |answer: FromProgram, why: &str| match answer {
        FromProgram::Refused(reason) => assert!(reason.contains(why), "{reason}"),
        other => panic!("refused, not {other:?}"),
    };
    let other = Token::generate().expect("random bits");
    let line = ToolSession::new().hello(&hello(&other)).expect("written");
    refused(first(address, &line), "secret");
    let later = Hello {
        core: CORE_VERSION + 1,
        ..hello(&token)
    };
    let line = ToolSession::new().hello(&later).expect("written");
    refused(first(address, &line), "version");
    let pause = encode(
        &Message::Request {
            id: 0,
            method: "play/pause".to_owned(),
            params: uwui_agent::Value::Null,
        },
        0,
    )
    .expect("written");
    refused(first(address, &pause), "hello");
    assert!(matches!(
        Client::connect(address, &other, &agent(), &client()),
        Err(ChannelError::Refused(_))
    ));
    assert!(listener.next().is_none(), "no request reached the program");
}

#[test]
fn a_family_of_another_version_is_refused_alone_and_the_rest_served() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let mut families = Test::families();
    for family in &mut families {
        if family.name == "editing" {
            family.version += 1;
        }
    }
    let (client, welcome) = Client::connect_speaking(
        listener.address(),
        &token,
        &agent(),
        &client(),
        families,
        Box::new(|_| {}),
    )
    .expect("welcomed");
    assert_eq!(welcome.refused.len(), 1, "{welcome:?}");
    assert_eq!(welcome.refused[0].family.name, "editing");
    assert_eq!(client.refused(), welcome.refused, "kept for the tool");
    assert_eq!(welcome.served.len(), Test::FAMILIES.len() - 1);
    let program = thread::spawn(move || {
        loop {
            if let Some(incoming) = listener.next() {
                assert_eq!(incoming.request(), &Request::Pause);
                incoming.answer(Reply::Done);
                return listener;
            }
            thread::yield_now();
        }
    });
    let edit = Request::Edit { edit: Edit::Undo };
    assert!(
        matches!(
            client.request(&edit),
            Err(ChannelError::Session(uwui_agent::AgentError::NotServed(family))) if family == "editing"
        ),
        "the tool's end sends nothing of a family not served"
    );
    let (reply, _) = client.request(&Request::Pause).expect("the rest is served");
    assert_eq!(reply, Reply::Done);
    let listener = program.join().expect("answered");
    assert!(
        listener.next().is_none(),
        "the edit never reached the program"
    );
}

#[test]
fn the_program_answers_a_family_not_served_or_parameters_that_do_not_read_and_serves_on() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let mut stream = connect(listener.address());
    let mut session = ToolSession::new();
    let mut speaking = hello(&token);
    speaking.families = vec![Family::new("play", 1)];
    stream
        .write_all(&session.hello(&speaking).expect("written"))
        .expect("sent");
    assert!(matches!(
        read(&mut stream, &mut session),
        FromProgram::Welcomed(_)
    ));
    let mut ask = |method: &str, params| {
        let line = encode(
            &Message::Request {
                id: 41,
                method: method.to_owned(),
                params,
            },
            0,
        )
        .expect("written");
        stream.write_all(&line).expect("sent");
        let mut reader = Reader::new(Limits {
            line: MAX_LINE,
            bytes: 0,
        });
        match receive(&mut stream, &mut reader).expect("answered").message {
            Message::Response {
                id: Some(41),
                outcome: Err(fault),
            } => fault.code,
            other => panic!("a failure, not {other:?}"),
        }
    };
    assert_eq!(
        ask("editing/undo", uwui_agent::Value::Null),
        Fault::NOT_SERVED
    );
    assert_eq!(
        ask("play/rewind", uwui_agent::Value::Null),
        Fault::NO_METHOD
    );
    let steps = uwui_agent::write(&"three").expect("written");
    assert_eq!(ask("play/step", steps), Fault::BAD_PARAMS);
    assert!(listener.next().is_none(), "none reached the program");
}

#[test]
fn connections_that_send_no_hello_are_bounded_in_number_and_in_time() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let silent: Vec<Stream> = (0..MAX_WAITING)
        .map(|_| connect(listener.address()))
        .collect();
    // One more is closed unread, at once.
    let mut one_more = connect(listener.address());
    one_more
        .set_read_timeout(Some(HELLO_TIMEOUT / 2))
        .expect("a timeout");
    let mut rest = Vec::new();
    one_more.read_to_end(&mut rest).expect("closed");
    assert!(rest.is_empty());
    // The others are told why once their time has passed, which lets new connections in.
    for mut stream in silent {
        let mut reader = Reader::new(Limits::HELLO);
        let frame = receive(&mut stream, &mut reader).expect("answered");
        assert!(
            matches!(&frame.message, Message::Response { id: None, outcome: Err(fault) } if fault.message.contains("hello")),
            "{frame:?}"
        );
    }
    let mut accepted = None;
    for _ in 0..100 {
        if let Ok(client) = Client::connect(listener.address(), &token, &agent(), &client()) {
            accepted = Some(client);
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(accepted.is_some(), "a tool with the token connects again");
}

#[test]
fn a_request_is_answered_in_well_under_the_delay_of_an_acknowledgement() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let stop = Arc::new(AtomicBool::new(false));
    // The program's side: answers each request at once, with a payload as a capture has.
    let answering = {
        let stop = Arc::clone(&stop);
        thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                match listener.next() {
                    Some(incoming) => incoming.answer_with(Reply::Done, Arc::new(vec![7; 64])),
                    None => thread::yield_now(),
                }
            }
        })
    };
    let mut times: Vec<Duration> = (0..21)
        .map(|_| {
            let started = Instant::now();
            let (reply, payload) = client.request(&Request::State).expect("answered");
            assert_eq!((reply, payload.len()), (Reply::Done, 64));
            started.elapsed()
        })
        .collect();
    stop.store(true, Ordering::Relaxed);
    answering.join().expect("answered");
    times.sort();
    let median = times[times.len() / 2];
    println!(
        "a request answered in {median:?}, the median of {}",
        times.len()
    );
    // A message written in pieces, on a transport that waits for the acknowledgement of the last
    // piece before it sends the next, as TCP did on the loopback before ADR-0321, takes 40 ms or
    // more.
    assert!(median < Duration::from_millis(20), "{median:?}");
}

/// A request of the interface's family crosses as the family's own, sent at the core's level,
/// and its answer is read as the family's reply, where its JSON would read as one of the program's
/// own: an image. The program's own requests refuse it.
#[test]
fn the_interface_s_requests_and_replies_cross_as_its_family_s() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let capture = Request::Interface {
        request: interface::Request::CaptureElement {
            element: "main/open".to_owned(),
        },
    };
    let image = interface::Reply::Image {
        width: 2,
        height: 1,
    };
    let answering = {
        let (capture, image) = (capture.clone(), image.clone());
        thread::spawn(move || {
            for _ in 0..2 {
                let incoming = loop {
                    match listener.next() {
                        Some(incoming) => break incoming,
                        None => thread::yield_now(),
                    }
                };
                if *incoming.request() == capture {
                    let reply = Reply::Interface {
                        reply: image.clone(),
                    };
                    incoming.answer_with(reply, Arc::new(vec![9; 8]));
                } else {
                    incoming.answer(Reply::Image {
                        width: 2,
                        height: 1,
                    });
                }
            }
        })
    };
    let refused = client.send(&capture).err().expect("refused");
    assert!(
        matches!(refused, ChannelError::Session(_)) && crate::why(&refused).contains("send_call"),
        "the interface is asked at the core's level, not as the program's own: {refused}"
    );
    let (method, params) = uwui_agent::call(&interface::Request::CaptureElement {
        element: "main/open".to_owned(),
    })
    .expect("written");
    let (outcome, pixels) = client
        .send_call(&method, params)
        .expect("sent")
        .wait_outcome()
        .expect("answered");
    assert_eq!(
        outcome.and_then(uwui_agent::read::<interface::Reply>),
        Ok(image)
    );
    assert_eq!(pixels.len(), 8);
    let (reply, _) = client
        .request(&Request::Capture {
            view: String::new(),
        })
        .expect("answered");
    assert_eq!(
        reply,
        Reply::Image {
            width: 2,
            height: 1
        },
        "the program's own image"
    );
    answering.join().expect("answered");
}

/// A fault that the program gives crosses the channel with its code, which its tool reads.
#[test]
fn a_fault_crosses_with_its_code() {
    let (listener, token) = opened();
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    for code in [
        Fault::REFUSED,
        Fault::BAD_PARAMS,
        Fault::STALE,
        Fault::NOT_SERVED,
    ] {
        let pending = client.send(&Request::State).expect("sent");
        let failed = Reply::Failed {
            code,
            message: "why".to_owned(),
        };
        taken(&listener).answer(failed.clone());
        let (reply, _) = pending.wait_for(Duration::from_secs(10)).expect("answered");
        assert_eq!(reply, failed);
    }
}

/// A page of a list is within the line that its tool reads, and bound to the process, the
/// same on every connection.
#[test]
fn a_page_is_within_the_line_that_its_tool_reads() {
    let (listener, token) = opened();
    let mut stream = connect(listener.address());
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("a timeout");
    let mut session = ToolSession::new();
    let line = 64 << 10;
    let narrow = Hello {
        limits: Limits { line, bytes: 0 },
        ..hello(&token)
    };
    stream
        .write_all(&session.hello(&narrow).expect("written"))
        .expect("sent");
    assert!(matches!(
        read(&mut stream, &mut session),
        FromProgram::Welcomed(_)
    ));
    stream.write_all(&state_line(1)).expect("sent");
    let narrow = taken(&listener).page();
    assert_eq!(narrow.bytes, line - uwui_agent::page::MARGIN);
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let _pending = client.send(&Request::State).expect("sent");
    let wide = taken(&listener).page();
    assert_eq!(
        (wide.items, wide.bytes),
        (uwui_agent::page::MAX_ITEMS, uwui_agent::page::MAX_BYTES)
    );
    assert_eq!(wide.program, narrow.program, "one number for the process");
}

#[test]
fn a_request_to_a_program_that_stopped_is_answered_so() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    drop(listener);
    let (reply, _) = client.request(&Request::State).expect("answered");
    assert_eq!(reply, Reply::refused(STOPPED));
}

#[test]
fn a_second_hello_is_no_request() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let mut stream = connect(listener.address());
    let mut session = ToolSession::new();
    stream
        .write_all(&session.hello(&hello(&token)).expect("written"))
        .expect("sent");
    assert!(matches!(
        read(&mut stream, &mut session),
        FromProgram::Welcomed(_)
    ));
    let again = encode(
        &Message::Request {
            id: 1,
            method: uwui_agent::HELLO.to_owned(),
            params: uwui_agent::write(&hello(&token)).expect("written"),
        },
        0,
    )
    .expect("written");
    stream.write_all(&again).expect("sent");
    let mut reader = Reader::new(Limits {
        line: MAX_LINE,
        bytes: 0,
    });
    let frame = receive(&mut stream, &mut reader).expect("answered");
    assert!(
        matches!(&frame.message, Message::Response { id: Some(1), outcome: Err(fault) } if fault.code == Fault::INVALID),
        "{frame:?}"
    );
    assert!(listener.next().is_none());
}

#[test]
fn a_request_line_too_long_closes_the_connection_with_the_reason() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let mut stream = connect(listener.address());
    let mut session = ToolSession::new();
    stream
        .write_all(&session.hello(&hello(&token)).expect("written"))
        .expect("sent");
    assert!(matches!(
        read(&mut stream, &mut session),
        FromProgram::Welcomed(_)
    ));
    // The program may close before it has read all of it: what is left unsent is no failure.
    let _ = stream.write_all(&vec![b' '; MAX_REQUEST + 1]);
    let mut reader = Reader::new(Limits {
        line: MAX_LINE,
        bytes: 0,
    });
    let frame = receive(&mut stream, &mut reader).expect("answered");
    assert!(
        matches!(
            &frame.message,
            Message::Response {
                id: None,
                outcome: Err(_)
            }
        ),
        "{frame:?}"
    );
    let mut rest = Vec::new();
    let _ = stream.read_to_end(&mut rest);
    assert!(rest.is_empty(), "nothing follows the reason");
    assert!(listener.next().is_none());
}

#[test]
fn a_first_line_past_the_hello_s_limit_is_refused() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let mut stream = connect(listener.address());
    // The hello's limit, 4 KiB, which the listener's documentation promises, and one more.
    let _ = stream.write_all(&[b' '; 4 * 1024 + 1]);
    let mut reader = Reader::new(Limits {
        line: MAX_LINE,
        bytes: 0,
    });
    let frame = receive(&mut stream, &mut reader).expect("answered");
    assert!(
        matches!(&frame.message, Message::Response { id: None, outcome: Err(fault) } if fault.message.contains("line")),
        "{frame:?}"
    );
}

#[test]
fn a_request_past_the_hello_s_limit_and_a_long_answer_are_served() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let report = "r".repeat(256 * 1024);
    let program = {
        let report = report.clone();
        thread::spawn(move || {
            loop {
                if let Some(incoming) = listener.next() {
                    let Request::Apply { commands } = incoming.request() else {
                        panic!("the commands");
                    };
                    assert_eq!(commands[0].len(), 64 * 1024);
                    incoming.answer(Reply::Report { text: report });
                    return;
                }
                thread::yield_now();
            }
        })
    };
    let request = Request::Apply {
        commands: vec!["c".repeat(64 * 1024)],
    };
    let (reply, _) = client.request(&request).expect("answered");
    assert_eq!(reply, Reply::Report { text: report });
    program.join().expect("answered");
}

/// The next request that `listener` gives, waiting at most ten seconds for one.
fn taken(listener: &Listener) -> Incoming {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(incoming) = listener.next() {
            return incoming;
        }
        assert!(Instant::now() < until, "a request reached the program");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Waits at most ten seconds for `holds` to hold.
fn eventually(what: &str, holds: impl Fn() -> bool) {
    let until = Instant::now() + Duration::from_secs(10);
    while !holds() {
        assert!(Instant::now() < until, "{what}");
        thread::sleep(Duration::from_millis(1));
    }
}

fn opened() -> (Listener, Token) {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    (listener, token)
}

/// Each connection welcomed has a session number of its own, its requests all carrying it, among
/// those of every listener of the process: two listeners never give one number twice.
#[test]
fn each_session_is_numbered_once_in_the_process() {
    let (first, token) = opened();
    let (second, other_token) = opened();
    let one = Client::connect(first.address(), &token, &agent(), &client()).expect("accepted");
    let two = Client::connect(first.address(), &token, &agent(), &client()).expect("accepted");
    let three =
        Client::connect(second.address(), &other_token, &agent(), &client()).expect("accepted");
    let mut numbers = Vec::new();
    for (client, listener) in [
        (&one, &first),
        (&one, &first),
        (&two, &first),
        (&three, &second),
    ] {
        let pending = client.send(&Request::State).expect("sent");
        let incoming = taken(listener);
        numbers.push(incoming.session());
        let named = incoming.agent();
        assert_eq!(named.agent, agent(), "the token's agent too");
        assert_eq!(named.session, incoming.session());
        incoming.answer(Reply::Done);
        pending.wait_for(Duration::from_secs(10)).expect("answered");
    }
    assert_eq!(numbers[0], numbers[1], "one connection, one number");
    assert!(numbers[0] >= 1);
    let mut distinct = vec![numbers[0], numbers[2], numbers[3]];
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), 3, "{numbers:?}");
}

#[test]
fn two_requests_of_a_connection_are_answered_out_of_their_order() {
    let (listener, token) = opened();
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let first = client.send(&Request::Pause).expect("sent");
    let second = client.send(&Request::State).expect("sent");
    let (held, asked) = (taken(&listener), taken(&listener));
    assert_eq!(
        (held.request(), asked.request()),
        (&Request::Pause, &Request::State),
        "taken in their order"
    );
    // The second answered while the first is held.
    asked.answer(Reply::Done);
    let (reply, _) = second
        .wait_for(Duration::from_secs(10))
        .expect("the second's answer, first");
    assert_eq!(reply, Reply::Done);
    held.answer(Reply::refused("held"));
    let (reply, _) = first.wait_for(Duration::from_secs(10)).expect("answered");
    assert!(matches!(reply, Reply::Failed { .. }));
}

#[test]
fn a_request_cancelled_before_or_while_the_program_holds_it_is_answered_so() {
    let (listener, token) = opened();
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    // Cancelled before the program took it: answered so, and never given to the program.
    let pending = client.send(&Request::Pause).expect("sent");
    let id = pending.id();
    let connection = || Arc::clone(&locked(&listener.shared.connections)[0]);
    eventually("the request reached its connection's queue", || {
        locked(&connection().state).inbox.len() == 1
    });
    pending.cancel();
    eventually("the cancel was read", || {
        locked(&connection().state).cancelled.contains(&id)
    });
    assert!(listener.round().is_empty(), "the program never sees it");
    assert!(matches!(
        pending.wait_for(Duration::from_secs(10)),
        Err(ChannelError::Cancelled)
    ));
    // Cancelled while the program holds it, as an edit that waits for a drag's end.
    let pending = client.send(&Request::Pause).expect("sent");
    let held = taken(&listener);
    assert!(!held.cancelled());
    pending.cancel();
    eventually("the program sees it cancelled", || held.cancelled());
    held.cancel();
    assert!(matches!(
        pending.wait_for(Duration::from_secs(10)),
        Err(ChannelError::Cancelled)
    ));
    // The connection serves on.
    let pending = client.send(&Request::State).expect("sent");
    taken(&listener).answer(Reply::Done);
    assert_eq!(
        pending
            .wait_for(Duration::from_secs(10))
            .expect("answered")
            .0,
        Reply::Done
    );
}

#[test]
fn a_call_is_cancelled_from_another_thread_while_one_waits_for_its_outcome() {
    let (listener, token) = opened();
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    // A call at the core's level, held by the program as an edit that waits for a drag's end,
    // cancelled while another thread waits for it.
    let pending = client.send_call("play/pause", Value::Null).expect("sent");
    let canceller = pending.canceller();
    let waiting = thread::spawn(move || pending.wait_outcome());
    let held = taken(&listener);
    assert_eq!(held.request(), &Request::Pause);
    canceller.cancel();
    eventually("the program sees it cancelled", || held.cancelled());
    held.cancel();
    let (outcome, bytes) = waiting
        .join()
        .expect("the thread waited")
        .expect("answered");
    assert_eq!(outcome.map_err(|fault| fault.code), Err(Fault::CANCELLED));
    assert!(bytes.is_empty());
    // A call answered gives its result as the core read it.
    let pending = client.send_call("play/state", Value::Null).expect("sent");
    taken(&listener).answer(Reply::Done);
    let (outcome, _) = pending.wait_outcome().expect("answered");
    assert_eq!(
        outcome,
        Ok(uwui_agent::write(&Reply::Done).expect("written"))
    );
}

#[test]
fn a_connection_that_closes_cancels_what_the_program_holds_of_it() {
    let (listener, token) = opened();
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let _pending = client.send(&Request::Pause).expect("sent");
    let held = taken(&listener);
    assert!(!held.cancelled());
    drop(client);
    eventually("the program sees it cancelled", || held.cancelled());
}

/// Opens a connection by hand with `token`, welcomed, that reads nothing more.
fn deaf(listener: &Listener, token: &Token) -> Stream {
    let mut stream = connect(listener.address());
    let mut session = ToolSession::new();
    stream
        .write_all(&session.hello(&hello(token)).expect("written"))
        .expect("sent");
    assert!(matches!(
        read(&mut stream, &mut session),
        FromProgram::Welcomed(_)
    ));
    stream
}

/// The line of the request `id` to `play/state`, written by hand.
fn state_line(id: u64) -> Vec<u8> {
    encode(
        &Message::Request {
            id,
            method: "play/state".to_owned(),
            params: uwui_agent::Value::Null,
        },
        0,
    )
    .expect("written")
}

#[test]
fn eight_connections_are_welcomed_and_the_ninth_refused_with_the_reason() {
    let (listener, token) = opened();
    let connect = || Client::connect(listener.address(), &token, &agent(), &client());
    let mut welcomed: Vec<Client> = (0..MAX_WELCOMED)
        .map(|_| connect().expect("welcomed"))
        .collect();
    assert!(matches!(
        connect(),
        Err(ChannelError::Refused(reason)) if reason.contains("connections already")
    ));
    welcomed.pop();
    let until = Instant::now() + Duration::from_secs(10);
    while connect().is_err() {
        assert!(Instant::now() < until, "a place freed once one closed");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_connections_take_turns_each_first_in_its_turn() {
    let (listener, token) = opened();
    let connect =
        || Client::connect(listener.address(), &token, &agent(), &client()).expect("welcomed");
    let (one, two) = (connect(), connect());
    let mut pending = Vec::new();
    for client in [&one, &two] {
        pending.push(client.send(&Request::Pause).expect("sent"));
        pending.push(client.send(&Request::Resume).expect("sent"));
    }
    eventually("all four reached their queues", || {
        locked(&listener.shared.connections)
            .iter()
            .map(|connection| locked(&connection.state).inbox.len())
            .sum::<usize>()
            == 4
    });
    let first = listener.round();
    let second = listener.round();
    let requests = |round: &[Incoming]| {
        round
            .iter()
            .map(|incoming| incoming.request().clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        requests(&first),
        [Request::Pause, Request::Pause],
        "one of each"
    );
    assert_eq!(requests(&second), [Request::Resume, Request::Resume]);
    assert!(
        !Arc::ptr_eq(&first[0].connection, &second[0].connection),
        "the other connection comes first in the next round"
    );
    assert!(listener.round().is_empty() && !listener.waiting());
}

/// Reads the answers on `stream` as a tool's session does, until `count` came: each one's
/// number and its fault's code, if it failed.
fn answers(stream: &mut Stream, count: usize) -> Vec<(u64, Option<i64>)> {
    let mut reader = Reader::new(Limits {
        line: MAX_LINE,
        bytes: MAX_BYTES,
    });
    (0..count)
        .map(
            |_| match receive(stream, &mut reader).expect("answered").message {
                Message::Response {
                    id: Some(id),
                    outcome,
                } => (id, outcome.err().map(|fault| fault.code)),
                other => panic!("an answer, not {other:?}"),
            },
        )
        .collect()
}

#[test]
fn a_connection_has_sixteen_requests_in_flight_and_one_more_is_answered_busy() {
    let (listener, token) = opened();
    let mut stream = deaf(&listener, &token);
    for id in 1..=17 {
        stream.write_all(&state_line(id)).expect("sent");
    }
    // The program holds the sixteen it is given, and the seventeenth is refused.
    let mut held: Vec<_> = (0..InFlight::DEFAULT.requests)
        .map(|_| taken(&listener))
        .collect();
    assert_eq!(answers(&mut stream, 1), [(17, Some(Fault::BUSY))]);
    assert!(listener.next().is_none(), "no more reached the program");
    // An answer frees a place: the next one is taken.
    held.remove(0).answer(Reply::Done);
    assert_eq!(answers(&mut stream, 1), [(1, None)]);
    stream.write_all(&state_line(18)).expect("sent");
    taken(&listener).answer(Reply::Done);
    assert_eq!(answers(&mut stream, 1), [(18, None)]);
    drop(held);
}

#[test]
fn a_tool_that_sends_as_soon_as_it_reads_an_answer_is_never_answered_busy() {
    let (listener, token) = opened();
    let client = Arc::new(
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted"),
    );
    let stop = Arc::new(AtomicBool::new(false));
    let program = {
        let stop = Arc::clone(&stop);
        thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let round = listener.round();
                if round.is_empty() {
                    thread::yield_now();
                }
                for incoming in round {
                    incoming.answer(Reply::Done);
                }
            }
        })
    };
    // Four threads, each keeping five requests in flight: twenty asked for sixteen places.
    let askers: Vec<_> = (0..4)
        .map(|_| {
            let client = Arc::clone(&client);
            thread::spawn(move || {
                let mut flying = VecDeque::new();
                let mut busy = 0;
                for _ in 0..500 {
                    if flying.len() == 5 {
                        let pending: Pending = flying.pop_front().expect("in flight");
                        if let Reply::Failed { .. } = pending.wait().expect("answered").0 {
                            busy += 1;
                        }
                    }
                    flying.push_back(client.send(&Request::State).expect("sent"));
                }
                for pending in flying {
                    if let Reply::Failed { .. } = pending.wait().expect("answered").0 {
                        busy += 1;
                    }
                }
                busy
            })
        })
        .collect();
    let busy: usize = askers
        .into_iter()
        .map(|asker| asker.join().expect("asked"))
        .sum();
    stop.store(true, Ordering::Relaxed);
    program.join().expect("the program ends");
    assert_eq!(busy, 0, "requests answered busy");
}

#[test]
fn the_program_takes_and_reads_none_of_a_connection_whose_writer_is_behind() {
    let (listener, token) = opened();
    let mut stream = deaf(&listener, &token);
    let other = Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    for id in 1..=7 {
        stream.write_all(&state_line(id)).expect("sent");
    }
    let connection = Arc::clone(&locked(&listener.shared.connections)[0]);
    eventually("the seven reached their connection's queue", || {
        locked(&connection.state).inbox.len() == 7
    });
    // Six answers of 16 MiB, one image shared, pass the 64 MiB that a connection holds
    // unwritten, even with one of them in the socket's buffers already.
    let payload = Arc::new(vec![0_u8; 16 << 20]);
    let held: Vec<_> = (0..6).map(|_| taken(&listener)).collect();
    for incoming in held {
        incoming.answer_with(Reply::Done, Arc::clone(&payload));
    }
    assert!(!listener.waiting(), "nothing that the program may take");
    // The other connection is served meanwhile.
    let pending = other.send(&Request::Pause).expect("sent");
    let served = taken(&listener);
    assert_eq!(served.request(), &Request::Pause);
    served.answer(Reply::Done);
    pending.wait_for(Duration::from_secs(10)).expect("answered");
    // One more line, which the reader would queue at once if it read it, is not read.
    stream.write_all(&state_line(8)).expect("sent");
    thread::sleep(Duration::from_millis(300));
    assert_eq!(
        locked(&connection.state).inbox.len(),
        1,
        "the eighth was not read"
    );
    // Once the tool reads, the seventh is taken.
    let mut reading = stream.try_clone().expect("a clone");
    let reading = thread::spawn(move || {
        let mut rest = Vec::new();
        let _ = reading.read_to_end(&mut rest);
    });
    assert_eq!(taken(&listener).request(), &Request::State);
    stream.shutdown();
    let _ = reading.join();
}

#[test]
fn past_the_program_s_bound_only_connections_with_nothing_unwritten_are_served() {
    let token = Token::generate().expect("random bits");
    let wakes = Arc::new(AtomicUsize::new(0));
    let listener = {
        let wakes = Arc::clone(&wakes);
        Listener::open(
            Some(token.clone()),
            Door::closed(),
            Grants::for_the_run(),
            "test",
            move || {
                wakes.fetch_add(1, Ordering::Relaxed);
            },
        )
        .expect("a port")
    };
    // Seven connections with fifteen answers of 4 MiB each, one image shared: 420 MiB, past
    // the program's 256 even with one answer of each in the socket's buffers, each within its
    // own 64. Taken before any is answered, so that each is taken.
    let mut streams: Vec<_> = (0..7).map(|_| deaf(&listener, &token)).collect();
    for stream in &mut streams {
        for id in 1..=15 {
            stream.write_all(&state_line(id)).expect("sent");
        }
    }
    let held: Vec<_> = (0..7 * 15).map(|_| taken(&listener)).collect();
    let payload = Arc::new(vec![0_u8; 4 << 20]);
    for incoming in held {
        incoming.answer_with(Reply::Done, Arc::clone(&payload));
    }
    // One more on each, none of which is given, while a connection that reads is served.
    for stream in &mut streams {
        stream.write_all(&state_line(16)).expect("sent");
    }
    eventually("the sixteenths reached their queues", || {
        locked(&listener.shared.connections)
            .iter()
            .map(|connection| locked(&connection.state).inbox.len())
            .sum::<usize>()
            == 7
    });
    assert!(!listener.waiting());
    let reader =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let pending = reader.send(&Request::Pause).expect("sent");
    let served = taken(&listener);
    assert_eq!(served.request(), &Request::Pause);
    // Its answer, written, leaves it holding nothing again: the program is woken for what it
    // may take now, though the program stays past its bound.
    let before = wakes.load(Ordering::Relaxed);
    served.answer_with(Reply::Done, Arc::clone(&payload));
    pending.wait_for(Duration::from_secs(10)).expect("answered");
    eventually("the program is woken once it caught up", || {
        wakes.load(Ordering::Relaxed) > before
    });
    assert!(
        listener.round().is_empty(),
        "none of the sixteenths was given"
    );
}

#[test]
fn a_malformed_line_after_answers_waits_for_them_then_its_reason_and_frees_its_place() {
    let (listener, token) = opened();
    let mut stream = deaf(&listener, &token);
    let payload = Arc::new(vec![0_u8; 8 << 20]);
    for id in 1..=5 {
        stream.write_all(&state_line(id)).expect("sent");
    }
    for _ in 0..4 {
        taken(&listener).answer_with(Reply::Done, Arc::clone(&payload));
    }
    let held = taken(&listener);
    // A line that is not a message, the tool reading nothing: the connection stays open, its
    // writer blocked, and what the program holds of it changes nothing more.
    stream.write_all(b"not json\n").expect("sent");
    let connection = Arc::clone(&held.connection);
    eventually("the reader finished", || {
        locked(&connection.state).finishing
    });
    assert!(!locked(&connection.state).closed && held.cancelled());
    drop(held);
    // Then the tool goes before reading what it was sent.
    drop(stream);
    eventually("the connection's place is free", || {
        listener.shared.welcomed.load(Ordering::Relaxed) == 0
    });
    // A tool that reads gets the answers, then the reason, then the end; what it asked and the
    // program had not taken is never done.
    let mut stream = deaf(&listener, &token);
    stream.write_all(&state_line(1)).expect("sent");
    taken(&listener).answer(Reply::Done);
    stream.write_all(&state_line(3)).expect("sent");
    let held = taken(&listener);
    stream.write_all(&state_line(2)).expect("sent");
    let connection = Arc::clone(&locked(&listener.shared.connections)[0]);
    eventually("the second reached its connection's queue", || {
        locked(&connection.state).inbox.len() == 1
    });
    stream.write_all(b"not json\n").expect("sent");
    eventually("the reader finished", || {
        locked(&connection.state).finishing
    });
    assert!(listener.round().is_empty(), "the second is not done");
    assert!(
        held.cancelled(),
        "what the program holds changes nothing more"
    );
    drop(held);
    let mut reader = Reader::new(Limits {
        line: MAX_LINE,
        bytes: MAX_BYTES,
    });
    let first = receive(&mut stream, &mut reader).expect("answered").message;
    assert!(
        matches!(first, Message::Response { id: Some(1), .. }),
        "{first:?}"
    );
    let reason = receive(&mut stream, &mut reader)
        .expect("the reason")
        .message;
    assert!(
        matches!(
            reason,
            Message::Response {
                id: None,
                outcome: Err(_)
            }
        ),
        "{reason:?}"
    );
    let mut rest = Vec::new();
    stream.read_to_end(&mut rest).expect("closed");
    assert!(rest.is_empty());
}

#[test]
fn a_request_the_program_did_not_take_or_dropped_is_answered_that_it_stopped() {
    let (listener, token) = opened();
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let held = client.send(&Request::Pause).expect("sent");
    drop(taken(&listener));
    assert_eq!(
        held.wait_for(Duration::from_secs(10)).expect("answered").0,
        Reply::refused(STOPPED)
    );
    let queued = client.send(&Request::Pause).expect("sent");
    let connection = Arc::clone(&locked(&listener.shared.connections)[0]);
    eventually("it reached its connection's queue", || {
        locked(&connection.state).inbox.len() == 1
    });
    drop(listener);
    assert_eq!(
        queued
            .wait_for(Duration::from_secs(10))
            .expect("answered")
            .0,
        Reply::refused(STOPPED)
    );
}

#[test]
fn a_request_and_its_cancel_wake_the_program_and_an_answer_after_a_close_is_dropped() {
    let token = Token::generate().expect("random bits");
    let wakes = Arc::new(AtomicUsize::new(0));
    let listener = {
        let wakes = Arc::clone(&wakes);
        Listener::open(
            Some(token.clone()),
            Door::closed(),
            Grants::for_the_run(),
            "test",
            move || {
                wakes.fetch_add(1, Ordering::Relaxed);
            },
        )
        .expect("a port")
    };
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    assert_eq!(
        wakes.load(Ordering::Relaxed),
        1,
        "the welcome woke the program, for its mark, before the tool read it"
    );
    let pending = client.send(&Request::Pause).expect("sent");
    eventually("the request woke the program", || {
        wakes.load(Ordering::Relaxed) == 2
    });
    let held = taken(&listener);
    pending.cancel();
    eventually("the cancel woke it", || wakes.load(Ordering::Relaxed) == 3);
    drop(client);
    eventually("the close woke it", || wakes.load(Ordering::Relaxed) == 4);
    let connection = Arc::clone(&held.connection);
    held.answer(Reply::Done);
    assert!(
        locked(&connection.state).outbox.is_empty(),
        "nothing left to write"
    );
    assert_eq!(connection.unwritten.load(Ordering::Relaxed), 0);
}

#[test]
fn a_number_used_again_once_answered_is_not_cancelled() {
    let (listener, token) = opened();
    let mut stream = deaf(&listener, &token);
    stream.write_all(&state_line(7)).expect("sent");
    let held = taken(&listener);
    let cancel = encode(
        &Message::Event {
            method: uwui_agent::CANCEL.to_owned(),
            params: uwui_agent::write(&std::collections::BTreeMap::from([("id", 7)]))
                .expect("written"),
        },
        0,
    )
    .expect("written");
    stream.write_all(&cancel).expect("sent");
    eventually("the cancel was read", || held.cancelled());
    held.answer(Reply::Done);
    assert_eq!(answers(&mut stream, 1), [(7, None)]);
    stream.write_all(&state_line(7)).expect("sent");
    assert!(!taken(&listener).cancelled(), "the old cancel is gone");
}

#[test]
fn a_request_that_waits_past_its_time_is_cancelled_and_fails_so() {
    let (listener, token) = opened();
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let pending = client.send(&Request::Pause).expect("sent");
    let held = taken(&listener);
    assert!(matches!(
        pending.wait_for(Duration::from_millis(50)),
        Err(ChannelError::Io(error)) if error.kind() == io::ErrorKind::TimedOut
    ));
    eventually("the program sees it cancelled", || held.cancelled());
    held.cancel();
    // The connection serves on, the late answer dropped.
    let pending = client.send(&Request::State).expect("sent");
    taken(&listener).answer(Reply::Done);
    assert_eq!(
        pending
            .wait_for(Duration::from_secs(10))
            .expect("answered")
            .0,
        Reply::Done
    );
}

#[test]
fn answers_of_text_alone_count_against_the_bound_too() {
    let (listener, token) = opened();
    let mut stream = deaf(&listener, &token);
    for id in 1..=8 {
        stream.write_all(&state_line(id)).expect("sent");
    }
    let connection = Arc::clone(&locked(&listener.shared.connections)[0]);
    eventually("the eight reached their connection's queue", || {
        locked(&connection.state).inbox.len() == 8
    });
    // Seven reports of 12 MiB of text, and no bytes after them: past 64 MiB, even with one
    // of them in the socket's buffers already.
    let held: Vec<_> = (0..7).map(|_| taken(&listener)).collect();
    for incoming in held {
        incoming.answer(Reply::Report {
            text: "r".repeat(12 << 20),
        });
    }
    assert!(!listener.waiting(), "the eighth is held back");
    stream.shutdown();
}

/// The interface's answers count against the bound as they are written, its family's own
/// reply: seven lists of 12 MiB of names hold back the eighth request.
#[test]
fn the_interface_s_answers_count_against_the_bound_too() {
    let (listener, token) = opened();
    let mut stream = deaf(&listener, &token);
    for id in 1..=8 {
        stream.write_all(&state_line(id)).expect("sent");
    }
    let connection = Arc::clone(&locked(&listener.shared.connections)[0]);
    eventually("the eight reached their connection's queue", || {
        locked(&connection.state).inbox.len() == 8
    });
    let held: Vec<_> = (0..7).map(|_| taken(&listener)).collect();
    for incoming in held {
        let element = interface::ElementSummary {
            path: "main/list/#0".to_owned(),
            target: 0,
            role: "ListItem".to_owned(),
            name: "n".repeat(12 << 20),
            value: None,
            description: None,
            placeholder: None,
            states: Vec::new(),
            actions: Vec::new(),
            bounds: None,
            cut: Vec::new(),
        };
        incoming.answer(Reply::Interface {
            reply: interface::Reply::Elements {
                elements: vec![element],
                next: None,
            },
        });
    }
    assert!(!listener.waiting(), "the eighth is held back");
    stream.shutdown();
}

/// A tool's end written by hand, welcomed, that reads only when told to.
struct Subscriber {
    stream: Stream,
    session: ToolSession,
    reader: Reader,
}

impl Subscriber {
    fn open(listener: &Listener, token: &Token) -> Self {
        let mut stream = connect(listener.address());
        // A message that never comes fails the test rather than holds it.
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .expect("a timeout");
        let mut session = ToolSession::new();
        stream
            .write_all(&session.hello(&hello(token)).expect("written"))
            .expect("sent");
        let mut opened = Self {
            stream,
            session,
            reader: Reader::new(Limits {
                line: MAX_LINE,
                bytes: MAX_BYTES,
            }),
        };
        assert!(matches!(opened.next(), FromProgram::Welcomed(_)));
        opened
    }

    /// The next message, as the tool's session reads it.
    fn next(&mut self) -> FromProgram {
        let frame = receive(&mut self.stream, &mut self.reader).expect("a message");
        self.session
            .receive(frame)
            .expect("a message of the session")
    }

    /// Sends the request that `numbered` makes: its number.
    fn send(
        &mut self,
        numbered: impl FnOnce(&mut ToolSession) -> Result<(u64, Vec<u8>), uwui_agent::AgentError>,
    ) -> u64 {
        let (id, line) = numbered(&mut self.session).expect("written");
        self.stream.write_all(&line).expect("sent");
        id
    }

    fn subscribe(&mut self) -> u64 {
        self.send(|session| session.subscribe(&["play/time"]))
    }

    fn unsubscribe(&mut self) -> u64 {
        self.send(|session| session.unsubscribe(&["play/time"]))
    }

    fn state(&mut self) -> u64 {
        self.send(|session| session.request("play/state", Value::Null))
    }

    /// Sends a request that `listener` answers with `payload` after it, which blocks the
    /// connection's writer while the tool reads nothing: its number.
    fn block(&mut self, listener: &Listener, payload: &Arc<Vec<u8>>) -> u64 {
        let id = self.state();
        taken(listener).answer_with(Reply::Done, Arc::clone(payload));
        id
    }

    /// Reads the answer to the request `id`, which must come next.
    fn answer(&mut self, id: u64) -> Result<Value, Fault> {
        match self.next() {
            FromProgram::Response {
                id: answered,
                outcome,
                ..
            } if answered == id => outcome,
            other => panic!("the answer to {id}, not {other:?}"),
        }
    }

    /// Reads the event that must come next: the speed that it tells.
    fn event(&mut self) -> f64 {
        match self.next() {
            FromProgram::Event { method, params, .. } => {
                let Ok(Event::Time(time)) = Test::read_event(&method, params) else {
                    panic!("{method} reads as play/time");
                };
                time.speed
            }
            other => panic!("an event, not {other:?}"),
        }
    }
}

/// The result of an answer [`Reply::Done`].
fn done() -> Value {
    uwui_agent::write(&Reply::Done).expect("written")
}

/// The result of a subscription's answer, `{}`.
fn empty() -> Value {
    Value::Object(Default::default())
}

/// Game time running at `speed`.
fn at(speed: f64) -> Event {
    Event::Time(Time {
        paused: false,
        speed,
        held: false,
    })
}

/// An answer's bytes large enough that a writer blocks on them while its tool reads nothing.
fn blocking() -> Arc<Vec<u8>> {
    Arc::new(vec![0_u8; 32 << 20])
}

/// Waits until `listener` counts a subscription started after `before`, then publishes
/// `event`, as a program does at the end of its frame.
fn publish_once_subscribed(listener: &Listener, before: u64, event: &Event) {
    eventually("the subscription started", || {
        listener.subscriptions() > before && listener.wants("play/time")
    });
    listener.publish(event);
}

#[test]
fn a_subscription_s_first_value_follows_its_answer_then_each_change_once() {
    let (listener, token) = opened();
    let mut tool = Subscriber::open(&listener, &token);
    assert!(!listener.wants("play/time"), "nobody subscribed");
    // The writer blocked behind an answer, the subscription waits behind it: a value published
    // meanwhile is the program's of before the subscription, and is not written.
    let payload = blocking();
    let blocked = tool.block(&listener, &payload);
    let before = listener.subscriptions();
    let subscribed = tool.subscribe();
    let connection = Arc::clone(&locked(&listener.shared.connections)[0]);
    eventually("the subscription waits for the writer", || {
        locked(&connection.state)
            .outbox
            .iter()
            .any(|outgoing| matches!(outgoing, Outgoing::Subscribe { .. }))
    });
    listener.publish(&at(0.25));
    assert_eq!(tool.answer(blocked), Ok(done()));
    assert_eq!(tool.answer(subscribed), Ok(empty()));
    publish_once_subscribed(&listener, before, &at(1.0));
    assert_eq!(tool.event(), 1.0, "the current value, first");
    // An equal value is not written again; a change is.
    listener.publish(&at(1.0));
    listener.publish(&at(2.0));
    assert_eq!(tool.event(), 2.0);
}

#[test]
fn a_newer_value_replaces_one_not_written_and_one_equal_to_the_last_written_is_dropped() {
    let (listener, token) = opened();
    let mut tool = Subscriber::open(&listener, &token);
    let before = listener.subscriptions();
    let subscribed = tool.subscribe();
    assert_eq!(tool.answer(subscribed), Ok(empty()));
    publish_once_subscribed(&listener, before, &at(1.0));
    assert_eq!(tool.event(), 1.0);
    // A tool that reads nothing holds one value of the event, the newest.
    let payload = blocking();
    let blocked = tool.block(&listener, &payload);
    for step in 1..=1000 {
        listener.publish(&at(f64::from(step)));
    }
    assert_eq!(tool.answer(blocked), Ok(done()));
    assert_eq!(tool.event(), 1000.0, "the newest alone");
    // A change and its return before the writer takes either: nothing is written, the tool
    // being at the value again.
    let blocked = tool.block(&listener, &payload);
    listener.publish(&at(3.0));
    listener.publish(&at(1000.0));
    assert_eq!(tool.answer(blocked), Ok(done()));
    let asked = tool.state();
    taken(&listener).answer(Reply::Done);
    assert_eq!(tool.answer(asked), Ok(done()), "no event between");
}

#[test]
fn nothing_comes_after_the_answer_to_unsubscribe() {
    let (listener, token) = opened();
    let listener = Arc::new(listener);
    let mut tool = Subscriber::open(&listener, &token);
    let subscribed = tool.subscribe();
    assert_eq!(tool.answer(subscribed), Ok(empty()));
    eventually("the subscription started", || listener.wants("play/time"));
    let stop = Arc::new(AtomicBool::new(false));
    let program = {
        let (listener, stop) = (Arc::clone(&listener), Arc::clone(&stop));
        thread::spawn(move || {
            let mut speed = 1.0;
            while !stop.load(Ordering::Relaxed) {
                speed += 1.0;
                listener.publish(&at(speed));
                thread::yield_now();
            }
        })
    };
    let unsubscribed = tool.unsubscribe();
    loop {
        match tool.next() {
            FromProgram::Event { .. } => {}
            FromProgram::Response { id, outcome, .. } if id == unsubscribed => {
                assert_eq!(outcome, Ok(empty()));
                break;
            }
            other => panic!("an event or the answer, not {other:?}"),
        }
    }
    thread::sleep(Duration::from_millis(50));
    let asked = tool.state();
    taken(&listener).answer(Reply::Done);
    assert_eq!(tool.answer(asked), Ok(done()), "no event after");
    stop.store(true, Ordering::Relaxed);
    program.join().expect("the program ends");
    assert!(!listener.wants("play/time"), "its count fell");
}

#[test]
fn a_second_subscription_writes_the_current_value_again() {
    let (listener, token) = opened();
    let mut tool = Subscriber::open(&listener, &token);
    for _ in 0..2 {
        let before = listener.subscriptions();
        let subscribed = tool.subscribe();
        assert_eq!(tool.answer(subscribed), Ok(empty()));
        publish_once_subscribed(&listener, before, &at(1.0));
        assert_eq!(tool.event(), 1.0);
    }
}

/// Waits at most ten seconds for `connection`'s reader to read the cancel of `id`, while its
/// writer is blocked by an answer that the tool does not read ([`blocking`]); fails saying
/// what the connection holds. The cancel stays readable only until the writer takes the
/// request: a writer that the system let write the whole answer takes it at once, which the
/// failure's bytes unwritten tell (0, where a blocked writer holds the answer's).
fn cancel_read_while_blocked(connection: &Connection, id: u64) {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let state = locked(&connection.state);
        if state.cancelled.contains(&id) {
            return;
        }
        assert!(
            Instant::now() < until,
            "the cancel of {id} was not read: {} bytes unwritten, {} items to write, cancels \
             {:?}, the connection {}",
            connection.unwritten.load(Ordering::Relaxed),
            state.outbox.len(),
            state.cancelled,
            if state.closed { "closed" } else { "open" },
        );
        drop(state);
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_subscription_cancelled_before_its_answer_is_answered_so_and_starts_nothing() {
    let (listener, token) = opened();
    let mut tool = Subscriber::open(&listener, &token);
    let payload = blocking();
    let blocked = tool.block(&listener, &payload);
    let subscribed = tool.subscribe();
    let cancel = tool
        .session
        .cancel(subscribed)
        .expect("written")
        .expect("in flight");
    tool.stream.write_all(&cancel).expect("sent");
    let connection = Arc::clone(&locked(&listener.shared.connections)[0]);
    cancel_read_while_blocked(&connection, subscribed);
    assert_eq!(tool.answer(blocked), Ok(done()));
    assert_eq!(
        tool.answer(subscribed).map_err(|fault| fault.code),
        Err(Fault::CANCELLED)
    );
    assert!(!listener.wants("play/time"), "nothing started");
    // The same of an end of subscriptions: they go on.
    let subscribed = tool.subscribe();
    assert_eq!(tool.answer(subscribed), Ok(empty()));
    let blocked = tool.block(&listener, &payload);
    let unsubscribed = tool.unsubscribe();
    let cancel = tool
        .session
        .cancel(unsubscribed)
        .expect("written")
        .expect("in flight");
    tool.stream.write_all(&cancel).expect("sent");
    cancel_read_while_blocked(&connection, unsubscribed);
    assert_eq!(tool.answer(blocked), Ok(done()));
    assert_eq!(
        tool.answer(unsubscribed).map_err(|fault| fault.code),
        Err(Fault::CANCELLED)
    );
    assert!(listener.wants("play/time"), "still subscribed");
}

#[test]
fn a_connection_that_closes_or_finishes_ends_its_subscriptions() {
    let (listener, token) = opened();
    let mut tool = Subscriber::open(&listener, &token);
    let subscribed = tool.subscribe();
    assert_eq!(tool.answer(subscribed), Ok(empty()));
    eventually("the subscription started", || listener.wants("play/time"));
    drop(tool);
    eventually("its count fell as it closed", || {
        !listener.wants("play/time")
    });
    // A line that is not a message, its writer blocked: the subscriptions end as the reader
    // finishes, so that no value published meanwhile is written, and the reason is the last
    // line.
    let mut tool = Subscriber::open(&listener, &token);
    let subscribed = tool.subscribe();
    assert_eq!(tool.answer(subscribed), Ok(empty()));
    eventually("the subscription started", || listener.wants("play/time"));
    let payload = blocking();
    let blocked = tool.block(&listener, &payload);
    tool.stream.write_all(b"not json\n").expect("sent");
    // The last welcomed, the first one closed perhaps still listed.
    let connection = Arc::clone(
        locked(&listener.shared.connections)
            .last()
            .expect("a connection"),
    );
    eventually("the reader finished", || {
        locked(&connection.state).finishing
    });
    assert!(
        !listener.wants("play/time"),
        "its count fell as its reader finished"
    );
    listener.publish(&at(5.0));
    assert_eq!(tool.answer(blocked), Ok(done()));
    assert!(matches!(tool.next(), FromProgram::Unreadable(_)));
    let mut rest = Vec::new();
    let _ = tool.stream.read_to_end(&mut rest);
    assert!(rest.is_empty(), "nothing after the reason");
}

#[test]
fn events_that_change_as_fast_as_they_are_written_hold_up_no_answer() {
    let (listener, token) = opened();
    let listener = Arc::new(listener);
    let mut tool = Subscriber::open(&listener, &token);
    let subscribed = tool.subscribe();
    assert_eq!(tool.answer(subscribed), Ok(empty()));
    eventually("the subscription started", || listener.wants("play/time"));
    // Answers left for a writer blocked behind the first, while the program publishes without
    // a pause.
    let payload = blocking();
    let blocked = tool.block(&listener, &payload);
    let asked: Vec<u64> = (0..14).map(|_| tool.state()).collect();
    for _ in &asked {
        taken(&listener).answer(Reply::Done);
    }
    let stop = Arc::new(AtomicBool::new(false));
    let program = {
        let (listener, stop) = (Arc::clone(&listener), Arc::clone(&stop));
        thread::spawn(move || {
            let mut speed = 1.0;
            while !stop.load(Ordering::Relaxed) {
                speed += 1.0;
                listener.publish(&at(speed));
            }
        })
    };
    assert_eq!(tool.answer(blocked), Ok(done()));
    // Between two answers, one event at most: the one that waited as the writer took the
    // next answer.
    let mut events = 0;
    let mut answered = Vec::new();
    while answered.len() < asked.len() {
        match tool.next() {
            FromProgram::Event { .. } => {
                events += 1;
                assert!(events <= 1, "{events} events between two answers");
            }
            FromProgram::Response { id, .. } => {
                answered.push(id);
                events = 0;
            }
            other => panic!("an event or an answer, not {other:?}"),
        }
    }
    assert_eq!(answered, asked);
    stop.store(true, Ordering::Relaxed);
    program.join().expect("the program ends");
}

#[test]
fn a_subscription_to_a_program_that_stopped_is_answered_so() {
    let (listener, token) = opened();
    let mut tool = Subscriber::open(&listener, &token);
    drop(listener);
    let subscribed = tool.subscribe();
    assert_eq!(
        tool.answer(subscribed).map_err(|fault| fault.message),
        Err(STOPPED.to_owned())
    );
}

#[test]
fn a_client_tells_its_owner_each_event_then_its_end_once() {
    let (listener, token) = opened();
    let (told, notices) = std::sync::mpsc::channel();
    let told = Mutex::new(told);
    let client = Client::connect_with(
        listener.address(),
        &token,
        &agent(),
        &client(),
        move |notice| {
            let _ = locked(&told).send(notice);
        },
    )
    .expect("accepted");
    assert_eq!(client.events(), ["play/time"]);
    assert!(matches!(
        client.subscribe(&["play/score"]),
        Err(ChannelError::Session(uwui_agent::AgentError::NotDeclared(
            _
        )))
    ));
    let before = listener.subscriptions();
    client.subscribe(&["play/time"]).expect("subscribed");
    publish_once_subscribed(&listener, before, &at(0.5));
    let wait = Duration::from_secs(10);
    assert!(matches!(
        notices.recv_timeout(wait).expect("told"),
        Notice::Event(Event::Time(time)) if time.speed == 0.5
    ));
    client.unsubscribe(&["play/time"]).expect("unsubscribed");
    drop(client);
    assert!(matches!(
        notices.recv_timeout(wait).expect("told"),
        Notice::Closed(_)
    ));
    assert!(
        notices.recv_timeout(Duration::from_millis(100)).is_err(),
        "told once, and nothing after"
    );
}

/// A subscription that the reader queued before a line that is not a message must not start
/// once the reader finished (ADR-0254: "a connection that closes, or whose reader finished,
/// drops its subscriptions with it"; listener.rs: "The reason is the last line written: no
/// event follows it").
#[test]
fn a_subscription_queued_before_the_reader_finishes_starts_nothing() {
    let (listener, token) = opened();
    let mut tool = Subscriber::open(&listener, &token);
    // Holds the writer while the reader reads the subscription, a request and the bad line.
    let first = Arc::new(vec![0_u8; 8 << 20]);
    let blocked = tool.block(&listener, &first);
    let subscribed = tool.subscribe();
    // Holds the writer again once it wrote the subscription's answer: larger than what the
    // socket's buffers can grow to, and both together below the connection's bound.
    let second = Arc::new(vec![0_u8; 48 << 20]);
    let held = tool.block(&listener, &second);
    tool.stream.write_all(b"not json\n").expect("sent");
    let connection = Arc::clone(
        locked(&listener.shared.connections)
            .last()
            .expect("a connection"),
    );
    eventually("the reader finished", || {
        locked(&connection.state).finishing
    });
    assert!(
        !listener.wants("play/time"),
        "nothing subscribed as the reader finished"
    );
    assert_eq!(tool.answer(blocked), Ok(done()));
    assert_eq!(tool.answer(subscribed), Ok(empty()));
    // The writer is held by the second answer's bytes now.
    let wanted = listener.wants("play/time");
    listener.publish(&at(7.0));
    assert_eq!(tool.answer(held), Ok(done()));
    let next = tool.next();
    assert!(
        !wanted && matches!(next, FromProgram::Unreadable(_)),
        "the reader had finished; the program was told the event is wanted: {wanted}; the next \
         message: {next:?}"
    );
}

/// Two subscriptions of one connection to an event count once: one unsubscribe ends it.
#[test]
fn two_subscriptions_of_a_connection_count_once() {
    let (listener, token) = opened();
    let mut tool = Subscriber::open(&listener, &token);
    for _ in 0..2 {
        let subscribed = tool.subscribe();
        assert_eq!(tool.answer(subscribed), Ok(empty()));
    }
    let unsubscribed = tool.unsubscribe();
    assert_eq!(tool.answer(unsubscribed), Ok(empty()));
    assert!(!listener.wants("play/time"), "one unsubscribe ends both");
}

/// An unsubscribe of an event that its connection did not subscribe to changes no count.
#[test]
fn an_unsubscribe_of_what_is_not_subscribed_changes_no_count() {
    let (listener, token) = opened();
    let mut first = Subscriber::open(&listener, &token);
    let mut second = Subscriber::open(&listener, &token);
    let subscribed = first.subscribe();
    assert_eq!(first.answer(subscribed), Ok(empty()));
    let unsubscribed = second.unsubscribe();
    assert_eq!(second.answer(unsubscribed), Ok(empty()));
    assert!(listener.wants("play/time"), "the first is still subscribed");
}

/// A subscription read just before the program stopped, still queued for the writer, is answered
/// as a request queued for the program is then: that the program has stopped, since no value will
/// follow (ADR-0254: "After the program stopped, a `subscribe` is answered as any request is
/// then").
#[test]
fn a_subscription_queued_as_the_program_stops_is_answered_so() {
    let (listener, token) = opened();
    let mut tool = Subscriber::open(&listener, &token);
    let payload = blocking();
    let blocked = tool.block(&listener, &payload);
    let subscribed = tool.subscribe();
    let connection = Arc::clone(&locked(&listener.shared.connections)[0]);
    eventually("the subscription waits for the writer", || {
        locked(&connection.state)
            .outbox
            .iter()
            .any(|outgoing| matches!(outgoing, Outgoing::Subscribe { .. }))
    });
    drop(listener);
    assert_eq!(tool.answer(blocked), Ok(done()));
    assert_eq!(
        tool.answer(subscribed).map_err(|fault| fault.message),
        Err(STOPPED.to_owned())
    );
}

/// No event follows the reason, the last line written (listener.rs: "The reason is the last
/// line written: no event follows it"), while a program publishes as the connection finishes.
#[test]
fn no_event_follows_the_reason() {
    let (listener, token) = opened();
    let listener = Arc::new(listener);
    let mut tool = Subscriber::open(&listener, &token);
    let first = Arc::new(vec![0_u8; 8 << 20]);
    let blocked = tool.block(&listener, &first);
    let subscribed = tool.subscribe();
    tool.stream.write_all(b"not json\n").expect("sent");
    let connection = Arc::clone(
        locked(&listener.shared.connections)
            .last()
            .expect("a connection"),
    );
    eventually("the reader finished", || {
        locked(&connection.state).finishing
    });
    let stop = Arc::new(AtomicBool::new(false));
    let program = {
        let (listener, stop) = (Arc::clone(&listener), Arc::clone(&stop));
        thread::spawn(move || {
            let mut speed = 1.0;
            while !stop.load(Ordering::Relaxed) {
                speed += 1.0;
                listener.publish(&at(speed));
                thread::yield_now();
            }
        })
    };
    assert_eq!(tool.answer(blocked), Ok(done()));
    assert_eq!(tool.answer(subscribed), Ok(empty()));
    loop {
        match tool.next() {
            FromProgram::Unreadable(_) => break,
            FromProgram::Event { .. } => {}
            other => panic!("an event or the reason, not {other:?}"),
        }
    }
    tool.stream
        .set_read_timeout(Some(Duration::from_millis(500)))
        .expect("a timeout");
    let mut after = 0;
    while after < 3 && receive(&mut tool.stream, &mut tool.reader).is_ok() {
        after += 1;
    }
    stop.store(true, Ordering::Relaxed);
    program.join().expect("the program ends");
    assert_eq!(after, 0, "messages after the reason");
}

#[test]
fn a_client_s_notices_may_call_the_client_and_a_refused_subscription_says_why() {
    let (listener, token) = opened();
    let slot: Arc<std::sync::OnceLock<Arc<Client>>> = Arc::default();
    let (told, notices) = std::sync::mpsc::channel();
    let told = Mutex::new(told);
    let client = {
        let slot = Arc::clone(&slot);
        Arc::new(
            Client::connect_with(
                listener.address(),
                &token,
                &agent(),
                &client(),
                move |notice| {
                    // Called outside the client's lock: the client answers.
                    let broken = slot.get().map(|client| client.is_broken());
                    let _ = locked(&told).send((notice, broken));
                },
            )
            .expect("accepted"),
        )
    };
    let _ = slot.set(Arc::clone(&client));
    let before = listener.subscriptions();
    client.subscribe(&["play/time"]).expect("subscribed");
    publish_once_subscribed(&listener, before, &at(2.0));
    let (notice, broken) = notices
        .recv_timeout(Duration::from_secs(10))
        .expect("told, the client answering");
    assert!(matches!(notice, Notice::Event(_)) && broken == Some(false));
    drop(listener);
    assert!(matches!(
        client.subscribe(&["play/time"]),
        Err(ChannelError::Refused(why)) if why == STOPPED
    ));
}

/// The times from 21 publications of `play/time` to their events' arrival at a client's
/// notices, each read on the client's thread, sorted; `capture` sends a request answered with
/// that many bytes just before each publication, so that the event waits behind them.
fn event_times(capture: usize) -> Vec<Duration> {
    let (listener, token) = opened();
    let (told, arrivals) = std::sync::mpsc::channel();
    let told = Mutex::new(told);
    let client = Client::connect_with(
        listener.address(),
        &token,
        &agent(),
        &client(),
        move |notice| {
            if let Notice::Event(_) = notice {
                let _ = locked(&told).send(Instant::now());
            }
        },
    )
    .expect("accepted");
    let before = listener.subscriptions();
    client.subscribe(&[Event::TIME]).expect("subscribed");
    publish_once_subscribed(&listener, before, &at(0.0));
    let wait = Duration::from_secs(30);
    arrivals.recv_timeout(wait).expect("the first value");
    let payload = Arc::new(vec![0_u8; capture]);
    let mut times: Vec<Duration> = (1..=21)
        .map(|step| {
            let pending = (capture > 0).then(|| {
                let pending = client.send(&Request::State).expect("sent");
                taken(&listener).answer_with(Reply::Done, Arc::clone(&payload));
                pending
            });
            let published = Instant::now();
            listener.publish(&at(f64::from(step)));
            let arrived = arrivals.recv_timeout(wait).expect("the event");
            if let Some(pending) = pending {
                pending.wait_for(wait).expect("the capture's answer");
            }
            arrived.saturating_duration_since(published)
        })
        .collect();
    times.sort();
    times
}

#[test]
fn an_event_reaches_its_tool_in_well_under_the_delay_of_an_acknowledgement() {
    // Each just after a small answer, as on Play's connection: a writer that waited for the
    // acknowledgement of the answer before it wrote the event would take 40 ms or more.
    let times = event_times(64);
    let median = times[times.len() / 2];
    println!(
        "an event told in {median:?}, the median of {}, the slowest {:?}",
        times.len(),
        times[times.len() - 1]
    );
    // As a request's answer: a message written in pieces, on a transport that waits for the
    // acknowledgement of the last piece, takes 40 ms or more.
    assert!(median < Duration::from_millis(20), "{median:?}");
}

/// The time from a publication to its event behind a 4K capture's answer, 3840 × 2160 pixels
/// of four bytes, which the writer writes first: a measure, timed only at rest, in a release
/// build (`cargo test --release -p uwui-agent-channel --lib an_event_behind -- --ignored
/// --nocapture`).
#[test]
#[ignore = "a measure, run by hand at rest"]
fn an_event_behind_a_capture() {
    for (what, capture) in [("alone", 0), ("behind a 4K capture", 3840 * 2160 * 4)] {
        let times = event_times(capture);
        println!(
            "an event {what}: {:?} the median of {}, {:?} the slowest",
            times[times.len() / 2],
            times.len(),
            times[times.len() - 1]
        );
    }
}

#[test]
fn a_peer_of_another_user_is_closed_before_its_hello() {
    let token = Token::generate().expect("random bits");
    let user = crate::sys::user().expect("this process's user");
    let listener = Listener::open_for(
        user.other(),
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("bound");
    let mut stream = connect(listener.address());
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("a timeout");
    let hello = ToolSession::new().hello(&hello(&token)).expect("written");
    // The program may close before the hello is written whole.
    let _ = stream.write_all(&hello);
    let mut answered = Vec::new();
    let _ = stream.read_to_end(&mut answered);
    assert!(answered.is_empty(), "nothing answers: {answered:?}");
    assert!(
        Client::connect(listener.address(), &token, &agent(), &client()).is_err(),
        "a client is refused too"
    );
    assert!(listener.next().is_none(), "no request reached the program");
    assert_eq!(listener.shared.welcomed.load(Ordering::Relaxed), 0);
}

#[test]
fn a_tool_refuses_a_program_of_another_user_before_its_hello() {
    let (listener, token) = opened();
    let user = crate::sys::user().expect("this process's user");
    let refused = Client::connect_for(
        &user.other(),
        listener.address(),
        &token.to_string(),
        &agent(),
        &client(),
        Test::families(),
        Box::new(|_| {}),
    );
    assert!(
        matches!(&refused, Err(ChannelError::Io(error)) if error.kind() == io::ErrorKind::PermissionDenied),
        "{:?}",
        refused.err()
    );
    // The program never read a hello, which holds the token.
    assert_eq!(listener.shared.welcomed.load(Ordering::Relaxed), 0);
}

#[test]
fn a_process_s_listeners_of_one_name_each_listen_at_their_own() {
    let token = Token::generate().expect("random bits");
    let first = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "twice",
        || {},
    )
    .expect("bound");
    let second = Listener::open(
        Some(token.clone()),
        Door::closed(),
        Grants::for_the_run(),
        "twice",
        || {},
    )
    .expect("bound");
    assert_ne!(first.address(), second.address());
    for listener in [&first, &second] {
        let client =
            Client::connect(listener.address(), &token, &agent(), &client()).expect("welcomed");
        let pending = client.send(&Request::Pause).expect("sent");
        taken(listener).answer(Reply::Done);
        assert_eq!(pending.wait().expect("answered").0, Reply::Done);
    }
}

#[test]
fn a_listener_dropped_takes_no_more_connections() {
    let (listener, token) = opened();
    let address = listener.address().clone();
    drop(listener);
    eventually("the listener's name is gone", || {
        Client::connect(&address, &token, &agent(), &client()).is_err()
    });
}

/// A listener whose door asks the person, started by no tool, its grants kept for the run.
fn asking() -> Listener {
    let listener =
        Listener::open(None, Door::asking(), Grants::for_the_run(), "test", || {}).expect("a port");
    // As a host whose interface shows the mark.
    listener.set_marked(true);
    listener
}

/// The end of `attach`, within ten seconds: a test whose protection is gone fails at once rather
/// than at the tool's ten minutes.
fn ended<T>(attach: thread::JoinHandle<T>) -> T {
    eventually("the attach ended", || attach.is_finished());
    attach.join().expect("joined")
}

/// Attaches `agent` to `listener` on a thread of its own, with `grant`: the person's answer comes
/// meanwhile.
fn attaching(
    listener: &Listener,
    agent: &str,
    grant: Option<Token>,
) -> thread::JoinHandle<Result<(Client, Option<Token>), ChannelError>> {
    let (address, agent) = (listener.address().clone(), Named::new(agent, "1"));
    thread::spawn(move || Client::attach(&address, grant.as_ref(), &agent, &client(), |_| {}))
}

/// The agent that the listener asks about, once one asks.
fn asked(listener: &Listener) -> Agent {
    eventually("a hello asks the person", || listener.asked().is_some());
    listener.asked().expect("asked")
}

/// A hello without a token waits while the person is asked, named as it names itself and its
/// executable as the system does; allowed this time, it is welcomed without a grant, served, marked
/// and detached by the person.
#[test]
fn a_hello_without_a_token_waits_for_the_person_s_answer() {
    let listener = asking();
    let attach = attaching(&listener, "an agent", None);
    let agent = asked(&listener);
    assert_eq!(agent.agent.name, "an agent");
    assert_eq!(agent.client, client());
    let own = std::env::current_exe()
        .expect("the tests' executable")
        .to_string_lossy()
        .into_owned();
    assert_eq!(agent.executable.as_deref(), Some(own.as_str()));
    assert!(listener.attached().is_empty(), "not attached while asked");
    let allow = Decision::AllowOnce(agent.session, Level::Act);
    assert!(listener.decide(allow).is_some());
    assert!(listener.decide(allow).is_none(), "answered once");
    let (connection, grant) = attach.join().expect("joined").expect("welcomed");
    assert!(grant.is_none(), "allowed this time");
    assert!(listener.asked().is_none());
    assert_eq!(
        listener.attached(),
        [Attached {
            agent: agent.clone(),
            granted: false,
            level: Level::Act,
            asked_to_act: false,
        }]
    );
    let pending = connection.send(&Request::State).expect("sent");
    let incoming = taken(&listener);
    assert_eq!(incoming.session(), agent.session);
    assert_eq!(incoming.agent(), &agent, "as the person was asked about it");
    incoming.answer(Reply::Done);
    assert!(matches!(pending.wait(), Ok((Reply::Done, _))));
    assert!(listener.decide(Decision::Detach(agent.session)).is_some());
    eventually("detached", || connection.is_broken());
    eventually("no longer marked", || listener.attached().is_empty());
}

/// *Always* gives the tool a grant that lets the agent in again without a prompt, from its
/// executable; forgotten from the mark, the grant lets it in no more, and the person is asked.
#[test]
fn a_grant_lets_an_agent_in_again_until_the_person_forgets_it() {
    let listener = asking();
    let attach = attaching(&listener, "an agent", None);
    let agent = asked(&listener);
    assert!(listener.allow(agent.session, Level::Act, true));
    let (first, grant) = attach.join().expect("joined").expect("welcomed");
    let grant = grant.expect("a grant");
    drop(first);
    eventually("detached", || listener.attached().is_empty());
    let (again, none) = attaching(&listener, "an agent", Some(grant.clone()))
        .join()
        .expect("joined")
        .expect("welcomed by the grant");
    assert!(none.is_none(), "no new grant");
    assert!(listener.asked().is_none(), "nothing asked");
    let marked = listener.attached();
    assert_eq!(marked.len(), 1);
    assert!(marked[0].granted, "the mark offers to forget it");
    let session = marked[0].agent.session;
    assert!(listener.decide(Decision::Forget(session)).is_some());
    eventually("detached", || again.is_broken());
    let attach = attaching(&listener, "an agent", Some(grant));
    let agent = asked(&listener);
    assert!(listener.refuse(agent.session));
    assert!(matches!(
        attach.join().expect("joined"),
        Err(ChannelError::Refused(_))
    ));
}

/// A refusal refuses that agent and client for the run without asking again; another agent is
/// asked; the person is asked about one hello at a time, the oldest first, and a hello whose tool
/// leaves takes its question away.
#[test]
fn refusals_are_kept_for_the_run_and_hellos_asked_one_at_a_time() {
    let listener = asking();
    let first = attaching(&listener, "first", None);
    let asked_first = asked(&listener);
    let second = attaching(&listener, "second", None);
    eventually("both wait", || locked(&listener.shared.asks).len() == 2);
    assert_eq!(
        listener.asked(),
        Some(asked_first.clone()),
        "the oldest first"
    );
    assert!(listener.refuse(asked_first.session));
    let refused = first.join().expect("joined");
    assert!(
        matches!(&refused, Err(ChannelError::Refused(reason)) if reason.contains("refused")),
        "{:?}",
        refused.err()
    );
    let asked_second = asked(&listener);
    assert_eq!(asked_second.agent.name, "second");
    let again = attaching(&listener, "first", None).join().expect("joined");
    assert!(
        matches!(&again, Err(ChannelError::Refused(reason)) if reason.contains("rest of the program's run")),
        "{:?}",
        again.err()
    );
    // A raw hello that leaves while asked takes its question away.
    let mut leaving = connect(listener.address());
    let line = ToolSession::new()
        .hello(&Hello {
            agent: Named::new("leaving", "1"),
            secret: String::new(),
            ..hello(&Token::generate().expect("random bits"))
        })
        .expect("written");
    leaving.write_all(&line).expect("sent");
    eventually("two wait", || locked(&listener.shared.asks).len() == 2);
    leaving.shutdown();
    drop(leaving);
    eventually("the one that left is asked no more", || {
        locked(&listener.shared.asks).len() == 1
    });
    assert!(listener.allow(asked_second.session, Level::Act, false));
    assert!(second.join().expect("joined").is_ok());
}

/// A door that asks no one refuses a hello without the token, and welcomes the token; one that
/// asks welcomes the token too; turned off, it refuses the hellos that come, and the agents
/// attached stay.
#[test]
fn the_door_asks_only_where_the_person_turned_listening_on() {
    let (listener, token) = opened();
    let refused = attaching(&listener, "an agent", None)
        .join()
        .expect("joined");
    assert!(
        matches!(&refused, Err(ChannelError::Refused(reason)) if reason.contains("listens to no one")),
        "{:?}",
        refused.err()
    );
    assert!(!listener.asks());
    listener.set_asks(true);
    let attach = attaching(&listener, "an agent", None);
    let agent = asked(&listener);
    assert!(listener.allow(agent.session, Level::Act, false));
    let (attached, _) = attach.join().expect("joined").expect("welcomed");
    let by_token = Client::connect(
        listener.address(),
        &token,
        &agent_named("a tool"),
        &client(),
    )
    .expect("the token welcomed");
    listener.set_asks(false);
    let refused = attaching(&listener, "another", None)
        .join()
        .expect("joined");
    assert!(matches!(refused, Err(ChannelError::Refused(_))));
    assert_eq!(listener.attached().len(), 2, "the agents attached stay");
    drop((attached, by_token));
}

fn agent_named(name: &str) -> Named {
    Named::new(name, "1")
}

/// The mark leaves out the tool that drives the program for the person, which the token's pass for
/// it lets in, whatever its names, and names every other agent, one that the token let in under one
/// name included; the program tells their requests apart the same way.
#[test]
fn the_mark_leaves_out_the_tool_that_drives_the_program_for_the_person() {
    let (listener, token) = opened();
    let editor = Named::new("an editor", "1");
    let own = Client::connect(
        listener.address(),
        &token.for_the_person(),
        &agent_named("whatever"),
        &editor,
    )
    .expect("welcomed");
    let mcp = Client::connect(listener.address(), &token, &editor, &editor).expect("welcomed");
    eventually("both attached", || {
        locked(&listener.shared.connections).len() == 2
    });
    let marked = listener.attached();
    assert_eq!(marked.len(), 1, "{marked:?}");
    assert_eq!(marked[0].agent.agent.name, "an editor");
    assert!(!marked[0].granted);
    for (client, for_the_person) in [(&own, true), (&mcp, false)] {
        let pending = client.send(&Request::Pause).expect("sent");
        let incoming = taken(&listener);
        assert_eq!(incoming.for_the_person(), for_the_person);
        assert_eq!(incoming.level(), Level::Everything);
        // The person changes the level of the agents that the mark names alone.
        let lowered = listener.decide(Decision::LookOnly(incoming.session()));
        assert_eq!(lowered.is_some(), !for_the_person);
        incoming.answer(Reply::Done);
        pending.wait().expect("answered");
    }
}

/// The code of the refusal of `request`, sent, the program taking nothing of it.
fn refused(listener: &Listener, request: Result<Pending, ChannelError>) -> i64 {
    let pending = request.expect("sent");
    eventually("a request came", || listener.waiting());
    assert!(listener.next().is_none(), "it reached the program");
    match pending.wait_outcome() {
        Ok((Err(fault), _)) => fault.code,
        other => panic!("not refused: {other:?}"),
    }
}

/// Sends `request`, which the program takes and answers.
fn served(listener: &Listener, client: &Client, request: &Request) {
    let pending = client.send(request).expect("sent");
    let incoming = taken(listener);
    assert_eq!(incoming.request(), request);
    incoming.answer(Reply::Done);
    let answered = pending.wait_for(Duration::from_secs(10));
    assert!(matches!(answered, Ok((Reply::Done, _))), "{answered:?}");
}

/// A request past its session's level is refused, the program seeing nothing of it, and those that
/// follow it are served; an agent that the person let in acts, but asks nothing that the person lends to
/// none.
#[test]
fn a_request_past_its_session_s_level_is_refused_and_the_next_served() {
    let (listener, token) = opened();
    let connect = |secret: &Token| {
        Client::connect(listener.address(), secret, &agent(), &client()).expect("welcomed")
    };
    let looks = connect(&token.for_agent(Level::Look, &agent(), &client()));
    served(&listener, &looks, &Request::State);
    assert_eq!(
        refused(&listener, looks.send(&Request::Pause)),
        Fault::NOT_ALLOWED
    );
    let past = looks.send(&Request::Pause).expect("sent");
    let next = looks.send(&Request::State).expect("sent");
    eventually("both queued", || {
        let connections = locked(&listener.shared.connections);
        locked(&connections[0].state).inbox.len() == 2
    });
    let incoming = listener.next().expect("the next one, in the same turn");
    assert_eq!(incoming.request(), &Request::State);
    incoming.answer(Reply::Done);
    assert!(matches!(past.wait(), Ok((Reply::Failed { .. }, _))));
    assert!(matches!(next.wait(), Ok((Reply::Done, _))));
    let widest = connect(&token);
    served(&listener, &widest, &Request::Save);

    listener.set_asks(true);
    let attach = attaching(&listener, "an agent", None);
    let let_in = asked(&listener);
    assert!(listener.allow(let_in.session, Level::Act, false));
    let (allowed, _) = ended(attach).expect("welcomed");
    assert_eq!(listener.level(let_in.session), Some(Level::Act));
    served(&listener, &allowed, &Request::Pause);
    assert_eq!(
        refused(&listener, allowed.send(&Request::Save)),
        Fault::NOT_ALLOWED
    );
}

/// An agent that the person lets look alone acts no more at once, what it queued included, by none
/// of its sessions, those that come later through the token included; once the person let each act
/// again, those that come act.
#[test]
fn an_agent_that_the_person_lets_look_alone_acts_no_more_whatever_lets_it_in() {
    let (listener, token) = opened();
    let connect = || {
        Client::connect(
            listener.address(),
            &token,
            &agent_named("an agent"),
            &client(),
        )
        .expect("welcomed")
    };
    let sessions = || -> Vec<u64> {
        listener
            .attached()
            .iter()
            .map(|attached| attached.agent.session)
            .collect()
    };
    let (first, second) = (connect(), connect());
    let other = Client::connect(listener.address(), &token, &agent_named("other"), &client())
        .expect("welcomed");
    eventually("three attached", || sessions().len() == 3);
    let queued = first.send(&Request::Pause).expect("sent");
    eventually("queued", || listener.waiting());
    assert!(listener.decide(Decision::LookOnly(sessions()[0])).is_some());
    assert!(listener.next().is_none(), "what it queued is refused");
    assert!(matches!(
        queued.wait(),
        Ok((
            Reply::Failed {
                code: Fault::NOT_ALLOWED,
                ..
            },
            _
        ))
    ));
    assert_eq!(
        refused(&listener, second.send(&Request::Pause)),
        Fault::NOT_ALLOWED,
        "its other session too"
    );
    served(&listener, &first, &Request::State);
    served(&listener, &other, &Request::Pause);
    drop(first);
    eventually("it left", || sessions().len() == 2);
    let back = connect();
    eventually("it came back", || sessions().len() == 3);
    assert_eq!(
        refused(&listener, back.send(&Request::Pause)),
        Fault::NOT_ALLOWED,
        "the token gives it no more"
    );
    // The session that the person lets act again, alone.
    let came_back = *sessions().last().expect("three");
    assert!(listener.decide(Decision::LetAct(came_back)).is_some());
    served(&listener, &back, &Request::Pause);
    assert_eq!(
        refused(&listener, second.send(&Request::Pause)),
        Fault::NOT_ALLOWED
    );
    drop(back);
    eventually("it left again", || sessions().len() == 2);
    let still = connect();
    eventually("it came back again", || sessions().len() == 3);
    assert_eq!(
        refused(&listener, still.send(&Request::Pause)),
        Fault::NOT_ALLOWED,
        "one of its sessions still looks alone"
    );
    for session in sessions() {
        listener.decide(Decision::LetAct(session));
    }
    served(&listener, &connect(), &Request::Pause);
    assert!(
        listener.decide(Decision::LookOnly(u64::MAX)).is_none(),
        "no session"
    );
    assert_eq!(listener.level(u64::MAX), None);
}

/// An agent let in to look alone, as the pass of the editor's makes one enter the played
/// game, acts once the person lets it.
#[test]
fn the_person_lets_act_an_agent_let_in_to_look() {
    let (listener, token) = opened();
    let looks = Client::connect(
        listener.address(),
        &token.for_agent(Level::Look, &agent_named("an agent"), &client()),
        &agent_named("an agent"),
        &client(),
    )
    .expect("welcomed");
    eventually("attached", || listener.attached().len() == 1);
    let session = listener.attached()[0].agent.session;
    assert!(
        listener.decide(Decision::LetAct(session)).is_some(),
        "the listener says that it did what the person decided"
    );
    assert_eq!(listener.level(session), Some(Level::Act));
    drop(looks);
}

/// The person let act each session that looks alone, but one that left meanwhile: the
/// agent that comes back acts, since none of its sessions looks alone.
#[test]
fn an_agent_acts_once_none_of_its_sessions_looks_alone() {
    let (listener, token) = opened();
    let connect = || {
        Client::connect(
            listener.address(),
            &token,
            &agent_named("an agent"),
            &client(),
        )
        .expect("welcomed")
    };
    let (first, second) = (connect(), connect());
    eventually("both attached", || listener.attached().len() == 2);
    let one = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::LookOnly(one)).is_some());
    // The second leaves, looking alone; then the person lets the only one left act.
    drop(second);
    eventually("it left", || listener.attached().len() == 1);
    // The program's frame, which takes nothing, drops the closed connection.
    assert!(listener.next().is_none());
    let left = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::LetAct(left)).is_some());
    assert_eq!(listener.level(left), Some(Level::Everything));
    drop(first);
    eventually("both left", || listener.attached().is_empty());
    let back = connect();
    eventually("it came back", || listener.attached().len() == 1);
    let session = listener.attached()[0].agent.session;
    assert_eq!(listener.level(session), Some(Level::Everything));
    drop(back);
}

/// The person let act the session that stays, the other gone just before, its
/// connection closed and not dropped yet, or once it is: the same.
#[test]
fn a_closed_session_keeps_no_agent_looking_alone() {
    let (listener, token) = opened();
    let connect = || {
        Client::connect(
            listener.address(),
            &token,
            &agent_named("an agent"),
            &client(),
        )
        .expect("welcomed")
    };
    let (first, second) = (connect(), connect());
    eventually("both attached", || listener.attached().len() == 2);
    let one = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::LookOnly(one)).is_some());
    drop(second);
    eventually("it left", || listener.attached().len() == 1);
    let left = listener.attached()[0].agent.session;
    // No frame came between: the closed connection is held still.
    assert!(listener.decide(Decision::LetAct(left)).is_some());
    let back = connect();
    eventually("it came back", || listener.attached().len() == 2);
    let session = listener.attached()[1].agent.session;
    assert_eq!(listener.level(session), Some(Level::Everything));
    drop((first, back));
}

/// A tool of the person's under the names of an agent that looks alone keeps its level.
#[test]
fn the_person_s_tool_keeps_its_level_whatever_agents_share_its_names() {
    let (listener, token) = opened();
    let names = Named::new("one name", "1");
    let agent = Client::connect(listener.address(), &token, &names, &names).expect("welcomed");
    eventually("attached", || listener.attached().len() == 1);
    let session = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::LookOnly(session)).is_some());
    let own = Client::connect(listener.address(), &token.for_the_person(), &names, &names)
        .expect("welcomed");
    served(&listener, &own, &Request::Pause);
    assert_eq!(
        refused(&listener, agent.send(&Request::Pause)),
        Fault::NOT_ALLOWED
    );
}

/// An agent lowered while another of its hellos waits for the person: allowed, that one has the
/// level that the person chooses for it, the first looking alone still.
#[test]
fn a_hello_allowed_after_its_agent_was_lowered_has_the_level_that_the_person_chooses() {
    let listener = asking();
    let (first, _) = let_in(&listener, "an agent", |session| {
        Decision::AllowOnce(session, Level::Act)
    });
    let lowered = listener.attached()[0].agent.session;
    let mut waiting = Vec::new();
    for level in [Level::Look, Level::Act] {
        waiting.push((level, attaching(&listener, "an agent", None)));
        eventually("it waits", || {
            locked(&listener.shared.asks).len() == waiting.len()
        });
    }
    assert!(listener.decide(Decision::LookOnly(lowered)).is_some());
    for (level, attach) in waiting {
        let waits = asked(&listener).session;
        let allow = Decision::AllowOnce(waits, level);
        assert!(listener.decide(allow).is_some());
        let (client, _) = ended(attach).expect("welcomed");
        assert_eq!(client.level(), Some(level));
        assert_eq!(listener.level(waits), Some(level));
        assert_eq!(listener.level(lowered), Some(Level::Look));
    }
    drop(first);
}

/// What is logged on the test's thread while `run` runs: each event's message.
fn logged(run: impl FnOnce()) -> Vec<String> {
    use tracing::field::{Field, Visit};
    use tracing::span::{Attributes, Id, Record};

    #[derive(Clone, Default)]
    struct Messages(Arc<Mutex<Vec<String>>>);
    impl Visit for Messages {
        fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
            if field.name() == "message" {
                locked(&self.0).push(format!("{value:?}"));
            }
        }
    }
    impl tracing::Subscriber for Messages {
        fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
            true
        }
        fn new_span(&self, _: &Attributes<'_>) -> Id {
            Id::from_u64(1)
        }
        fn record(&self, _: &Id, _: &Record<'_>) {}
        fn record_follows_from(&self, _: &Id, _: &Id) {}
        fn event(&self, event: &tracing::Event<'_>) {
            event.record(&mut self.clone());
        }
        fn enter(&self, _: &Id) {}
        fn exit(&self, _: &Id) {}
    }
    // While one subscriber alone exists, tracing asks the thread that first reaches a line whether
    // anyone reads it, and keeps the answer: a thread of another test, without one, would silence it.
    static OTHER: std::sync::LazyLock<tracing::Dispatch> =
        std::sync::LazyLock::new(|| tracing::Dispatch::new(Messages::default()));
    std::sync::LazyLock::force(&OTHER);
    let messages = Messages::default();
    tracing::subscriber::with_default(messages.clone(), run);
    std::mem::take(&mut *locked(&messages.0))
}

/// The log says that an agent asked more than its level once for each session, however many times
/// it asks.
#[test]
fn a_request_past_its_level_is_logged_once_for_each_session() {
    let (listener, token) = opened();
    let connect = || {
        let pass = token.for_agent(Level::Look, &agent(), &client());
        Client::connect(listener.address(), &pass, &agent(), &client()).expect("welcomed")
    };
    for client in [connect(), connect()] {
        let said = logged(|| {
            for _ in 0..3 {
                refused(&listener, client.send(&Request::Pause));
            }
        });
        let asked = said
            .iter()
            .filter(|said| said.contains("asked more than its level"));
        assert_eq!(asked.count(), 1, "{said:?}");
    }
}

/// The hellos that wait for the person count among those served and those that wait: past them,
/// a hello is refused.
#[test]
fn hellos_that_wait_for_the_person_count_among_those_served() {
    let listener = asking();
    let waiting: Vec<_> = (0..MAX_WELCOMED)
        .map(|at| attaching(&listener, &format!("agent {at}"), None))
        .collect();
    eventually("every one asks", || {
        locked(&listener.shared.asks).len() == MAX_WELCOMED
    });
    let past = attaching(&listener, "past", None).join().expect("joined");
    assert!(
        matches!(&past, Err(ChannelError::Refused(reason)) if reason.contains("serves")),
        "{:?}",
        past.err()
    );
    while let Some(agent) = listener.asked() {
        assert!(listener.refuse(agent.session));
    }
    for attach in waiting {
        assert!(attach.join().expect("joined").is_err());
    }
}

/// A detach stops the agent at once: a request that it queued is taken no more, and one that the
/// program holds reads as cancelled, before its connection's threads end.
#[test]
fn a_detach_stops_the_agent_s_requests_at_once() {
    let listener = asking();
    let attach = attaching(&listener, "an agent", None);
    let agent = asked(&listener);
    assert!(listener.allow(agent.session, Level::Act, false));
    let (client, _) = attach.join().expect("joined").expect("welcomed");
    let held = client.send(&Request::State).expect("sent");
    let held_incoming = taken(&listener);
    let queued = client.send(&Request::Pause).expect("sent");
    eventually("queued", || listener.waiting());
    assert!(listener.decide(Decision::Detach(agent.session)).is_some());
    assert!(
        listener.next().is_none(),
        "nothing of its taken after the detach"
    );
    assert!(
        held_incoming.cancelled(),
        "what the program holds is cancelled"
    );
    held_incoming.cancel();
    drop((held, queued));
    eventually("detached", || client.is_broken());
}

/// The mark names an agent that the person allowed, whatever names it gives itself: the exception
/// is the token's alone.
#[test]
fn the_mark_names_an_allowed_agent_whose_agent_and_client_give_one_name() {
    let listener = asking();
    let (address, named) = (listener.address().clone(), Named::new("one name", "1"));
    let attach = thread::spawn(move || Client::attach(&address, None, &named, &named, |_| {}));
    let agent = asked(&listener);
    assert!(listener.allow(agent.session, Level::Act, false));
    let (client, _) = attach.join().expect("joined").expect("welcomed");
    assert_eq!(listener.attached().len(), 1, "marked");
    drop(client);
}

/// A listener dropped lets the hellos that wait for the person go: their tools see the end at
/// once, rather than after their own bound.
#[test]
fn a_listener_dropped_lets_the_hellos_that_wait_go() {
    let listener = asking();
    let attach = attaching(&listener, "an agent", None);
    let _ = asked(&listener);
    let dropped = Instant::now();
    drop(listener);
    assert!(ended(attach).is_err());
    assert!(
        dropped.elapsed() < Duration::from_secs(10),
        "told at once, not at the tool's bound"
    );
}

/// The person's refusal refuses the other hellos of that agent and client that wait too, without
/// asking about them.
#[test]
fn a_refusal_refuses_the_same_agent_s_other_hellos_that_wait() {
    let listener = asking();
    let first = attaching(&listener, "twice", None);
    let asked_first = asked(&listener);
    let second = attaching(&listener, "twice", None);
    let other = attaching(&listener, "another", None);
    eventually("three wait", || locked(&listener.shared.asks).len() == 3);
    assert!(listener.refuse(asked_first.session));
    let left = asked(&listener);
    assert_eq!(left.agent.name, "another", "asked next");
    for refused in [first, second] {
        assert!(matches!(ended(refused), Err(ChannelError::Refused(_))));
    }
    assert!(listener.refuse(left.session));
    assert!(other.join().expect("joined").is_err());
}

/// A listener shows no mark until its host says so: a granted hello waits until then, and is
/// welcomed without a question once the mark shows, while the door still asks and the grant still
/// holds; one whose listening was turned off meanwhile waits on.
#[test]
fn a_grant_waits_for_the_mark_while_the_door_asks() {
    let listener =
        Listener::open(None, Door::asking(), Grants::for_the_run(), "test", || {}).expect("a port");
    listener.set_marked(true);
    let attach = attaching(&listener, "granted", None);
    let agent = asked(&listener);
    assert!(listener.allow(agent.session, Level::Act, true));
    let (first, grant) = ended(attach).expect("welcomed");
    let grant = grant.expect("a grant");
    drop(first);
    eventually("detached", || listener.attached().is_empty());
    // Unmarked, as a new run before its interface shows: the grant waits.
    listener.set_marked(false);
    let attach = attaching(&listener, "granted", Some(grant.clone()));
    let _ = asked(&listener);
    listener.set_asks(false);
    listener.set_marked(true);
    assert!(listener.asked().is_some(), "listening off: it waits on");
    listener.set_asks(true);
    listener.set_marked(true);
    let (client, none) = ended(attach).expect("welcomed by its grant");
    assert!(none.is_none());
    assert!(listener.attached()[0].granted);
    drop(client);
}

/// A door that asks no one tells a grant's hello so, not that its secret is wrong.
#[test]
fn a_closed_door_refuses_a_grant_as_listening_to_no_one() {
    let listener = asking();
    let attach = attaching(&listener, "granted", None);
    let agent = asked(&listener);
    assert!(listener.allow(agent.session, Level::Act, true));
    let (first, grant) = ended(attach).expect("welcomed");
    drop(first);
    listener.set_asks(false);
    let refused = ended(attaching(&listener, "granted", grant));
    assert!(
        matches!(&refused, Err(ChannelError::Refused(reason)) if reason.contains("listens to no one")),
        "{:?}",
        refused.err()
    );
}

/// A program that answers, then ends at once, as one asked to stop does: its answer left before.
#[test]
fn a_listener_dropped_waits_for_its_last_answers_to_be_written() {
    let (listener, token) = opened();
    let client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("accepted");
    let pending = client.send(&Request::Pause).expect("sent");
    let connection = Arc::clone(&locked(&listener.shared.connections)[0]);
    taken(&listener).answer_with(Reply::Done, blocking());
    drop(listener);
    assert_eq!(connection.unwritten.load(Ordering::Relaxed), 0);
    let (reply, bytes) = pending.wait_for(Duration::from_secs(10)).expect("answered");
    assert_eq!(reply, Reply::Done);
    assert_eq!(bytes.len(), blocking().len());
}

/// Tools that read nothing hold up a program's end for one bounded wait, however many they are.
#[test]
fn a_listener_dropped_leaves_tools_that_read_nothing() {
    let (listener, token) = opened();
    let payload = blocking();
    let deaf: Vec<Stream> = (0..8)
        .map(|_| {
            let mut stream = deaf(&listener, &token);
            stream.write_all(&state_line(1)).expect("sent");
            taken(&listener).answer_with(Reply::Done, Arc::clone(&payload));
            stream
        })
        .collect();
    let before = Instant::now();
    drop(listener);
    let took = before.elapsed();
    assert!(took >= LAST_ANSWERS, "it waited: {took:?}");
    assert!(took < LAST_ANSWERS * 8, "one wait for them all: {took:?}");
    drop(deaf);
}

/// Attaches `name` to `listener`, the person letting it in as `decision` says of its session.
fn let_in(
    listener: &Listener,
    name: &str,
    decision: impl Fn(u64) -> Decision,
) -> (Client, Option<Token>) {
    let attach = attaching(listener, name, None);
    let agent = asked(listener);
    assert_eq!(
        listener.decide(decision(agent.session)),
        Some(agent),
        "whom the person decided about"
    );
    ended(attach).expect("welcomed")
}

/// The level of the one agent attached to `listener`, and whether the mark says that it asked to
/// act.
fn marked(listener: &Listener) -> (Level, bool) {
    let attached = listener.attached();
    assert_eq!(attached.len(), 1, "{attached:?}");
    (attached[0].level, attached[0].asked_to_act)
}

/// An agent that the person let in to look is told so and changes nothing; the mark says that it
/// asked to act, the program woken once to show it, until the person chooses its level again.
#[test]
fn an_agent_let_in_to_look_changes_nothing_until_the_person_lets_it_act() {
    let woken = Arc::new(AtomicU64::new(0));
    let listener = {
        let woken = Arc::clone(&woken);
        let wake = move || {
            woken.fetch_add(1, Ordering::Relaxed);
        };
        Listener::open(None, Door::asking(), Grants::for_the_run(), "test", wake).expect("a port")
    };
    listener.set_marked(true);
    let (client, _) = let_in(&listener, "an agent", |session| {
        Decision::AllowOnce(session, Level::Look)
    });
    assert_eq!(client.level(), Some(Level::Look), "told as it attached");
    let session = listener.attached()[0].agent.session;
    served(&listener, &client, &Request::State);
    assert_eq!(marked(&listener), (Level::Look, false));
    let mut wakes = Vec::new();
    for _ in 0..2 {
        let pending = client.send(&Request::Pause).expect("sent");
        eventually("queued", || listener.waiting());
        let before = woken.load(Ordering::Relaxed);
        assert!(listener.next().is_none(), "the program saw it");
        wakes.push(woken.load(Ordering::Relaxed) - before);
        assert!(matches!(pending.wait(), Ok((Reply::Failed { .. }, _))));
    }
    assert_eq!(wakes, [1, 0], "woken to show the mark, once");
    assert_eq!(marked(&listener), (Level::Look, true));
    assert!(listener.decide(Decision::LetAct(session)).is_some());
    assert_eq!(marked(&listener), (Level::Act, false));
    served(&listener, &client, &Request::Pause);
    // What the person can lend to no agent is not said to them.
    assert_eq!(
        refused(&listener, client.send(&Request::Save)),
        Fault::NOT_ALLOWED
    );
    assert_eq!(marked(&listener), (Level::Act, false));
    assert!(listener.decide(Decision::LookOnly(session)).is_some());
    assert_eq!(marked(&listener), (Level::Look, false));
}

/// The person never lends more than [`Level::Act`], whatever the host's decision holds.
#[test]
fn the_person_lends_no_more_than_act() {
    let listener = asking();
    let (client, _) = let_in(&listener, "an agent", |session| {
        Decision::AllowAlways(session, Level::Everything)
    });
    assert_eq!(client.level(), Some(Level::Act));
    assert_eq!(marked(&listener).0, Level::Act);
}

/// A folder of the test's own, removed as it ends.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("uwui-agent-channel-listener-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        Self(path)
    }

    /// A run of the program, whose grants are kept in the folder.
    fn run(&self) -> Listener {
        let grants = Grants::open(self.0.join("grants.kdl")).expect("read");
        let listener = Listener::open(None, Door::asking(), grants, "test", || {}).expect("a port");
        listener.set_marked(true);
        listener
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A grant gives back in the next run the level that the person gave it with, and the one that the
/// person lowered it to; what the person lets it do more lasts for the run.
#[test]
fn a_grant_gives_its_level_back_in_the_next_run() {
    for (given, then, next) in [
        (Level::Look, None, Level::Look),
        (Level::Act, None, Level::Act),
        (
            Level::Act,
            Some(Decision::LookOnly as fn(u64) -> _),
            Level::Look,
        ),
        (
            Level::Look,
            Some(Decision::LetAct as fn(u64) -> _),
            Level::Look,
        ),
    ] {
        let folder = Folder::new(&format!("level-{given}-{}", then.is_some()));
        let first = folder.run();
        let (client, grant) = let_in(&first, "an agent", |session| {
            Decision::AllowAlways(session, given)
        });
        assert_eq!(client.level(), Some(given));
        if let Some(then) = then {
            let session = first.attached()[0].agent.session;
            assert!(first.decide(then(session)).is_some());
        }
        drop((client, first));
        let second = folder.run();
        let (client, _) = ended(attaching(&second, "an agent", grant)).expect("welcomed");
        assert!(second.asked().is_none(), "nothing asked");
        assert_eq!(client.level(), Some(next), "{given}, {}", then.is_some());
        assert_eq!(marked(&second), (next, false));
    }
}

/// An agent that the person detached comes back in this run by no secret: where the program
/// listens, the person is asked again, and may let it in.
#[test]
fn an_agent_detached_comes_back_only_as_the_person_allows_it() {
    let folder = Folder::new("detached");
    let listener = folder.run();
    let (client, grant) = let_in(&listener, "an agent", |session| {
        Decision::AllowAlways(session, Level::Act)
    });
    let session = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::Detach(session)).is_some());
    eventually("detached", || client.is_broken());
    let back = attaching(&listener, "an agent", grant.clone());
    let again = asked(&listener);
    listener.set_marked(true);
    assert!(
        listener.attached().is_empty(),
        "its grant lets it in no more"
    );
    assert!(
        listener
            .decide(Decision::AllowAlways(again.session, Level::Look))
            .is_some()
    );
    let (client, newer) = ended(back).expect("welcomed");
    assert_eq!(client.level(), Some(Level::Look));
    // The person allowed it always anew: that grant lets it in again.
    drop(client);
    eventually("it left", || listener.attached().is_empty());
    let (client, _) = ended(attaching(&listener, "an agent", newer.clone())).expect("welcomed");
    drop(client);
    drop(listener);
    // The next run knows nothing of the detach.
    let next = folder.run();
    let (client, _) = ended(attaching(&next, "an agent", newer)).expect("welcomed");
    drop(client);
}

/// Nor by the token, where the program asks no one: it is refused, told why; the person's own tool
/// comes in still, whatever its names.
#[test]
fn an_agent_detached_is_refused_whatever_the_token_that_it_holds() {
    let (listener, token) = opened();
    let connect = || Client::connect(listener.address(), &token, &agent(), &client());
    let first = connect().expect("welcomed");
    eventually("attached", || listener.attached().len() == 1);
    let session = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::Detach(session)).is_some());
    eventually("detached", || first.is_broken());
    let refused = connect();
    assert!(
        matches!(&refused, Err(ChannelError::Refused(reason)) if reason.contains("detached")),
        "{:?}",
        refused.err()
    );
    // The person's own tool is no agent: it comes in still.
    let own = Client::connect(
        listener.address(),
        &token.for_the_person(),
        &agent(),
        &client(),
    );
    assert!(own.is_ok(), "{:?}", own.err());
}

/// A pass lets in the agent and client that it was drawn for, at its level, and no other names.
#[test]
fn a_pass_lets_in_the_agent_that_it_was_drawn_for_alone() {
    let (listener, token) = opened();
    let pass = token.for_agent(Level::Look, &agent_named("an agent"), &client());
    let connect =
        |name: &str| Client::connect(listener.address(), &pass, &agent_named(name), &client());
    let looks = connect("an agent").expect("welcomed");
    assert_eq!(looks.level(), Some(Level::Look));
    assert!(matches!(connect("another"), Err(ChannelError::Refused(_))));
}

/// The program that drives this one for the person lowers an agent, or detaches it, attached here
/// or not yet: it looks alone, or comes in no more, by the token or a pass, and no other agent
/// does.
#[test]
fn the_person_s_program_limits_an_agent_attached_or_yet_to_come() {
    let (listener, token) = opened();
    let connect = |name: &str| {
        let names = agent_named(name);
        let pass = token.for_agent(Level::Act, &names, &client());
        Client::connect(listener.address(), &pass, &names, &client())
    };
    let first = connect("an agent").expect("welcomed");
    let other = connect("other").expect("welcomed");
    eventually("both attached", || listener.attached().len() == 2);
    listener.look_only(&agent_named("an agent"), &client());
    listener.look_only(&agent_named("to come"), &client());
    for client in [&first, &connect("to come").expect("welcomed")] {
        assert_eq!(
            refused(&listener, client.send(&Request::Pause)),
            Fault::NOT_ALLOWED
        );
    }
    served(&listener, &other, &Request::Pause);
    listener.detach_agent(&agent_named("an agent"), &client());
    listener.detach_agent(&agent_named("never came"), &client());
    eventually("detached", || first.is_broken());
    for name in ["an agent", "never came"] {
        assert!(
            matches!(connect(name), Err(ChannelError::Refused(_))),
            "{name}"
        );
    }
    served(&listener, &other, &Request::Pause);
}

/// The agent `name` let in always at *Act*, detached, then let in always at *Look*: the grant that
/// the detach set aside, and the newer.
fn detached_then_granted(listener: &Listener) -> (Option<Token>, Option<Token>) {
    let (client, older) = let_in(listener, "an agent", |session| {
        Decision::AllowAlways(session, Level::Act)
    });
    let session = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::Detach(session)).is_some());
    eventually("detached", || client.is_broken());
    let (client, newer) = let_in(listener, "an agent", |session| {
        Decision::AllowAlways(session, Level::Look)
    });
    assert_eq!(client.level(), Some(Level::Look));
    drop(client);
    eventually("it left", || listener.attached().is_empty());
    (older, newer)
}

/// Attaches `name` with `grant`, which must let no one in: the person is asked, and refuses.
fn asked_despite(listener: &Listener, name: &str, grant: Option<Token>) {
    let attach = attaching(listener, name, grant);
    eventually("asked, or let in", || {
        listener.asked().is_some() || attach.is_finished()
    });
    let asked = listener.asked().expect("let in without a prompt");
    assert!(listener.decide(Decision::Refuse(asked.session)).is_some());
    assert!(ended(attach).is_err());
}

/// A grant given after a detach lets the agent in; the one before it does not, neither in this run
/// nor, replaced, in the next.
#[test]
fn a_new_grant_brings_back_none_of_those_before_it() {
    let folder = Folder::new("older");
    let listener = folder.run();
    let (older, newer) = detached_then_granted(&listener);
    let (client, _) = ended(attaching(&listener, "an agent", newer.clone())).expect("welcomed");
    assert_eq!(client.level(), Some(Level::Look));
    drop(client);
    asked_despite(&listener, "an agent", older.clone());
    drop(listener);
    asked_despite(&folder.run(), "an agent", older);
    let next = folder.run();
    let (client, _) = ended(attaching(&next, "an agent", newer)).expect("welcomed");
    assert_eq!(client.level(), Some(Level::Look));
}

/// Allowed this time after a detach, the agent has no grant of the run again: the one from before
/// the detach stays without effect.
#[test]
fn an_agent_allowed_this_time_after_a_detach_gets_no_old_grant_back() {
    let listener = asking();
    let (client, older) = let_in(&listener, "an agent", |session| {
        Decision::AllowAlways(session, Level::Act)
    });
    let session = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::Detach(session)).is_some());
    eventually("detached", || client.is_broken());
    let (_client, none) = let_in(&listener, "an agent", |session| {
        Decision::AllowOnce(session, Level::Act)
    });
    assert!(none.is_none());
    asked_despite(&listener, "an agent", older);
}

/// Forgotten, an agent is asked about in later runs whatever grant it gives, one replaced by a
/// newer included.
#[test]
fn an_agent_forgotten_is_asked_about_whatever_grant_it_gives() {
    let folder = Folder::new("forgotten");
    let first = folder.run();
    let grants = [(); 2].map(|()| {
        let (client, grant) = let_in(&first, "an agent", |session| {
            Decision::AllowAlways(session, Level::Act)
        });
        drop(client);
        eventually("it left", || first.attached().is_empty());
        grant
    });
    let [older, newer] = grants;
    let (_client, _) = ended(attaching(&first, "an agent", newer.clone())).expect("welcomed");
    let session = first.attached()[0].agent.session;
    assert!(first.decide(Decision::Forget(session)).is_some());
    drop(first);
    for grant in [older, newer] {
        asked_despite(&folder.run(), "an agent", grant);
    }
}

/// A grant lets in the agent and the client that it was given to, under no other name: a detached
/// agent does not come back by calling itself something else.
#[test]
fn a_grant_lets_no_one_in_under_another_name() {
    let folder = Folder::new("renamed");
    let listener = folder.run();
    let (client, grant) = let_in(&listener, "an agent", |session| {
        Decision::AllowAlways(session, Level::Act)
    });
    asked_despite(&listener, "another name", grant.clone());
    let session = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::Detach(session)).is_some());
    eventually("detached", || client.is_broken());
    asked_despite(&listener, "a third name", grant);
}

/// What the person takes away as the agent's connection ends holds for its return: its number is
/// known a while after. Nothing can be given to it then.
#[test]
fn what_is_taken_from_an_agent_that_just_left_holds_for_its_return() {
    for decision in [
        Decision::LookOnly as fn(u64) -> Decision,
        Decision::Detach,
        Decision::Forget,
        Decision::LetAct,
    ] {
        let folder = Folder::new(&format!("left-{:?}", decision(0)));
        let listener = folder.run();
        let (client, grant) = let_in(&listener, "an agent", |session| {
            Decision::AllowAlways(session, Level::Act)
        });
        let agent = listener.attached()[0].agent.clone();
        drop(client);
        eventually("it left", || listener.attached().is_empty());
        assert!(listener.next().is_none());
        let decision = decision(agent.session);
        let gives = matches!(decision, Decision::LetAct(_));
        assert_eq!(listener.decide(decision), (!gives).then_some(agent));
        match decision {
            Decision::LookOnly(_) => {
                drop(listener);
                let next = folder.run();
                let (client, _) = ended(attaching(&next, "an agent", grant)).expect("welcomed");
                assert_eq!(client.level(), Some(Level::Look));
            }
            Decision::Detach(_) => asked_despite(&listener, "an agent", grant),
            Decision::Forget(_) => asked_despite(&folder.run(), "an agent", grant),
            _ => {}
        }
    }
}

/// An agent that looks alone acts again in its later sessions once the person allows one at *Act*
/// at the prompt, but not while another of its sessions still looks alone.
#[test]
fn allowed_to_act_at_the_prompt_an_agent_looks_alone_no_more_unless_a_session_of_its_does() {
    for looks_still in [false, true] {
        let listener = asking();
        let (client, _) = let_in(&listener, "an agent", |session| {
            Decision::AllowAlways(session, Level::Act)
        });
        let session = listener.attached()[0].agent.session;
        assert!(listener.decide(Decision::LookOnly(session)).is_some());
        if !looks_still {
            drop(client);
            eventually("it left", || listener.attached().is_empty());
        }
        let (_second, grant) = let_in(&listener, "an agent", |session| {
            Decision::AllowAlways(session, Level::Act)
        });
        let (third, _) = ended(attaching(&listener, "an agent", grant)).expect("welcomed");
        let level = if looks_still { Level::Look } else { Level::Act };
        assert_eq!(third.level(), Some(level), "another looks: {looks_still}");
    }
}

/// An agent whose grant waits for the mark to show is let in as things stand then: asked about once
/// the grant was forgotten or the agent detached, looking alone once it was lowered, there or in
/// the grant.
#[test]
fn a_grant_that_waits_for_the_mark_lets_in_as_the_person_decided_meanwhile() {
    let names = (Named::new("an agent", "1"), client());
    type Meanwhile = fn(&Listener, &(Named, Named));
    let cases: [(&str, Meanwhile, Option<Level>); 6] = [
        ("nothing", |_, _| {}, Some(Level::Act)),
        (
            "its grant forgotten",
            |listener, (agent, client)| {
                locked(&listener.shared.grants)
                    .forget(agent, client)
                    .expect("for the run");
            },
            None,
        ),
        (
            "its grant lowered",
            |listener, (agent, client)| {
                locked(&listener.shared.grants)
                    .lower(agent, client)
                    .expect("for the run");
            },
            Some(Level::Look),
        ),
        (
            "its grant set aside",
            |listener, (agent, client)| locked(&listener.shared.grants).set_aside(agent, client),
            None,
        ),
        (
            "detached",
            |listener, (agent, client)| locked(&listener.shared.door).set_detached(agent, client),
            None,
        ),
        (
            "lowered",
            |listener, (agent, client)| listener.look_only(agent, client),
            Some(Level::Look),
        ),
    ];
    for (what, meanwhile, level) in cases {
        let listener = asking();
        let (first, grant) = let_in(&listener, "an agent", |session| {
            Decision::AllowAlways(session, Level::Act)
        });
        drop(first);
        eventually("it left", || listener.attached().is_empty());
        listener.set_marked(false);
        let attach = attaching(&listener, "an agent", grant);
        asked(&listener);
        meanwhile(&listener, &names);
        listener.set_marked(true);
        let Some(level) = level else {
            let still = listener.asked().expect(what);
            assert!(listener.attached().is_empty(), "{what}");
            assert!(listener.decide(Decision::Refuse(still.session)).is_some());
            assert!(ended(attach).is_err(), "{what}");
            continue;
        };
        let (client, _) = ended(attach).expect(what);
        assert_eq!(client.level(), Some(level), "{what}");
        assert_eq!(marked(&listener).0, level, "{what}");
    }
}

/// The door judges a connection again as it is served: one whose agent the person detached
/// meanwhile is not.
#[test]
fn a_connection_whose_agent_was_detached_as_it_came_is_not_served() {
    let (listener, token) = opened();
    let _client =
        Client::connect(listener.address(), &token, &agent(), &client()).expect("welcomed");
    eventually("attached", || listener.attached().len() == 1);
    let connection = locked(&listener.shared.connections)
        .pop()
        .expect("attached");
    let proof = Proof::Token(Level::Act);
    assert!(listener.shared.serve(Arc::clone(&connection), proof));
    assert!(locked(&listener.shared.connections).pop().is_some());
    locked(&listener.shared.door).set_detached(&agent(), &client());
    assert!(!listener.shared.serve(connection, proof));
    assert!(locked(&listener.shared.connections).is_empty());
}

/// An agent that gave the program's token has all that the token gives; detached, then let in by
/// the person, it has what the person lends, whatever secret it holds.
#[test]
fn an_agent_detached_that_holds_the_token_acts_at_most() {
    let token = Token::generate().expect("random bits");
    let listener = Listener::open(
        Some(token.clone()),
        Door::asking(),
        Grants::for_the_run(),
        "test",
        || {},
    )
    .expect("a port");
    listener.set_marked(true);
    let (first, _) =
        ended(attaching(&listener, "an agent", Some(token.clone()))).expect("welcomed");
    assert_eq!(first.level(), Some(Level::Everything));
    let session = listener.attached()[0].agent.session;
    assert!(listener.decide(Decision::Detach(session)).is_some());
    eventually("detached", || {
        first.is_broken() && listener.attached().is_empty()
    });
    let back = attaching(&listener, "an agent", Some(token));
    let session = asked(&listener).session;
    assert!(
        listener
            .decide(Decision::AllowOnce(session, Level::Look))
            .is_some()
    );
    let (_client, _) = ended(back).expect("welcomed");
    assert!(listener.decide(Decision::LetAct(session)).is_some());
    assert_eq!(listener.level(session), Some(Level::Act));
}

/// What the person limits is the agent and its client of those names both: neither the same agent
/// in another client, nor the person's own tool, whatever its names.
#[test]
fn a_limit_is_of_the_agent_and_its_client_and_never_of_the_person_s_tool() {
    let (listener, token) = opened();
    let connect = |token: &Token, client: &Named| {
        Client::connect(listener.address(), token, &agent(), client).expect("welcomed")
    };
    let elsewhere = Named::new("another client", "1");
    let theirs = connect(&token, &client());
    let other = connect(&token, &elsewhere);
    let own = connect(&token.for_the_person(), &client());
    eventually("both marked", || listener.attached().len() == 2);
    listener.look_only(&agent(), &client());
    assert_eq!(
        refused(&listener, theirs.send(&Request::Pause)),
        Fault::NOT_ALLOWED
    );
    served(&listener, &other, &Request::Pause);
    served(&listener, &own, &Request::Pause);
    listener.detach_agent(&agent(), &client());
    eventually("detached", || theirs.is_broken());
    served(&listener, &other, &Request::Pause);
    served(&listener, &own, &Request::Pause);
}
