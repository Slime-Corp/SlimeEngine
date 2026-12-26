//! The families that a host serves, read into its own types.

use serde::{Deserialize, Serialize};
use uwui_agent::{AgentError, Family, Fault, Level, Value, actions, interface};

use crate::error::ChannelError;

/// The families of requests that a host serves through the channel, each at its version, and how
/// their messages read into the host's own types and are written from them. The listener and the
/// client are generic over it: the engine's families are `slime-channel`'s, the interface's is
/// `uwui_agent::interface`'s (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
///
/// The type that implements it is a name and holds nothing: the channel never makes one.
pub trait Families: 'static {
    /// A request of the families, read on a connection's thread before the host takes it.
    type Request: Send + 'static;
    /// What the host answers to a request, written on the connection's own thread.
    type Reply: Send + 'static;
    /// What the host tells a connection that subscribed to it.
    type Event: Send + 'static;

    /// The families served, each at its version, with the names of the events that it declares:
    /// a tool and a program that speak another version of one refuse that family alone, and the
    /// rest is served (`docs/adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md`).
    const FAMILIES: &'static [(&'static str, u32, &'static [&'static str])];

    /// The request that `method`, `family/name`, of `family` and `params` make.
    ///
    /// # Errors
    ///
    /// The fault that answers it: [`Fault::NO_METHOD`] for a method that the family does not hold,
    /// [`Fault::BAD_PARAMS`] for parameters that do not read.
    fn read_request(family: &str, method: &str, params: Value) -> Result<Self::Request, Fault>;

    /// The level that `request` asks of its session, which the listener checks before it gives the
    /// request to the host: a family says it of each of its requests, without a rule for those that
    /// it forgets.
    fn asks(request: &Self::Request) -> Level;

    /// The method and the parameters that carry `request`.
    ///
    /// # Errors
    ///
    /// When it is not written so, as a request whose family a tool sends at the core's level
    /// ([`Client::send_call`](crate::Client::send_call)): the reason, which the client gives as
    /// it sends nothing.
    fn write_request(request: &Self::Request) -> Result<(String, Value), ChannelError>;

    /// The outcome that carries `reply`: a value, or a fault of its code.
    ///
    /// # Errors
    ///
    /// When it cannot be written as JSON: the listener answers the request with the core's
    /// fault [`Fault::REFUSED`], saying why.
    fn write_reply(reply: &Self::Reply) -> Result<Result<Value, Fault>, AgentError>;

    /// How many bytes of JSON `reply` writes, as [`Families::write_reply`] writes it: what the
    /// listener counts of an answer that waits to be written.
    fn reply_size(reply: &Self::Reply) -> usize;

    /// The reply that an answer's `outcome` carries, a fault included.
    ///
    /// # Errors
    ///
    /// [`ChannelError::Malformed`] for a value that reads as no reply.
    fn read_reply(outcome: Result<Value, Fault>) -> Result<Self::Reply, ChannelError>;

    /// The method and the parameters that carry `event`.
    ///
    /// # Errors
    ///
    /// When it cannot be written as JSON: the event is logged, and not written.
    fn write_event(event: &Self::Event) -> Result<(String, Value), AgentError>;

    /// The event that `method` and `params` make.
    ///
    /// # Errors
    ///
    /// Why none: an event of a later version of its family is not one of the client's, and is
    /// dropped.
    fn read_event(method: &str, params: Value) -> Result<Self::Event, Fault>;

    /// [`Families::FAMILIES`], as the core's session names them.
    fn families() -> Vec<Family> {
        Self::FAMILIES
            .iter()
            .map(|&(name, version, _)| Family::new(name, version))
            .collect()
    }

    /// The events that [`Families::FAMILIES`] declare, as the core's session names them:
    /// `play/time`.
    fn events() -> Vec<String> {
        Self::FAMILIES
            .iter()
            .flat_map(|&(family, _, events)| {
                events.iter().map(move |name| format!("{family}/{name}"))
            })
            .collect()
    }
}

/// uwui's own families: what a program on uwui alone serves, and what a tool that drives only such
/// programs speaks: the interface's, `uwui_agent::interface`, and the declared actions',
/// `uwui_agent::actions`. A reply is its family's, or the fault that refuses the request; neither
/// declares an event.
#[derive(Debug)]
#[allow(clippy::exhaustive_structs, reason = "a name, which nothing makes")]
pub struct Uwui;

/// A request of [`Uwui`], of either family.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
#[allow(
    clippy::exhaustive_enums,
    reason = "a host answers every family that it serves"
)]
pub enum UwuiRequest {
    /// Of the interface's.
    Interface(interface::Request),
    /// Of the declared actions'.
    Actions(actions::Request),
}

impl From<interface::Request> for UwuiRequest {
    fn from(request: interface::Request) -> Self {
        Self::Interface(request)
    }
}

impl From<actions::Request> for UwuiRequest {
    fn from(request: actions::Request) -> Self {
        Self::Actions(request)
    }
}

/// What a host answers to a [`UwuiRequest`], of the same family, but a refusal. The families name
/// no two replies alike, by which one is read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[allow(clippy::exhaustive_enums, reason = "as its request")]
pub enum UwuiReply {
    /// Of the interface's.
    Interface(interface::Reply),
    /// Of the declared actions'.
    Actions(actions::Reply),
}

impl From<interface::Reply> for UwuiReply {
    fn from(reply: interface::Reply) -> Self {
        Self::Interface(reply)
    }
}

impl From<actions::Reply> for UwuiReply {
    fn from(reply: actions::Reply) -> Self {
        Self::Actions(reply)
    }
}

/// The events of [`Uwui`]: none.
#[derive(Debug)]
#[allow(clippy::exhaustive_enums, reason = "the families declare no event")]
pub enum NoEvent {}

impl Families for Uwui {
    type Request = UwuiRequest;
    type Reply = Result<UwuiReply, Fault>;
    type Event = NoEvent;

    const FAMILIES: &'static [(&'static str, u32, &'static [&'static str])] = &[
        (interface::FAMILY, interface::VERSION, interface::EVENTS),
        (actions::FAMILY, actions::VERSION, actions::EVENTS),
    ];

    fn read_request(family: &str, method: &str, params: Value) -> Result<UwuiRequest, Fault> {
        match family {
            actions::FAMILY => uwui_agent::read_call(method, params).map(UwuiRequest::Actions),
            _ => uwui_agent::read_call(method, params).map(UwuiRequest::Interface),
        }
    }

    fn asks(request: &UwuiRequest) -> Level {
        match request {
            UwuiRequest::Interface(request) => request.asks(),
            UwuiRequest::Actions(request) => request.asks(),
        }
    }

    fn write_request(request: &UwuiRequest) -> Result<(String, Value), ChannelError> {
        Ok(uwui_agent::call(request)?)
    }

    fn write_reply(reply: &Self::Reply) -> Result<Result<Value, Fault>, AgentError> {
        match reply {
            Ok(reply) => uwui_agent::write(reply).map(Ok),
            Err(fault) => Ok(Err(fault.clone())),
        }
    }

    fn reply_size(reply: &Self::Reply) -> usize {
        match reply {
            Ok(reply) => uwui_agent::json_size(reply),
            Err(fault) => fault.message.len(),
        }
    }

    fn read_reply(outcome: Result<Value, Fault>) -> Result<Self::Reply, ChannelError> {
        match outcome {
            Ok(value) => uwui_agent::read(value).map(Ok).map_err(|fault| {
                ChannelError::Malformed(format!("a reply that does not read: {}", fault.message))
            }),
            Err(fault) => Ok(Err(fault)),
        }
    }

    fn write_event(event: &NoEvent) -> Result<(String, Value), AgentError> {
        match *event {}
    }

    fn read_event(method: &str, _params: Value) -> Result<NoEvent, Fault> {
        Err(Fault::new(
            Fault::NO_METHOD,
            format!("uwui's families declare no event, `{method}` neither"),
        ))
    }
}

/// The tests' families: a host's own, `play` and `editing`, of a few requests, and the
/// interface's, as a host on uwui serves them.
#[cfg(test)]
pub(crate) mod testing {
    use serde::{Deserialize, Serialize};
    use uwui_agent::{AgentError, Fault, Level, Value, interface};

    use super::Families;
    use crate::error::ChannelError;

    /// The tests' families.
    pub(crate) struct Test;

    /// A request of the tests' families.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "method", content = "params")]
    pub(crate) enum Request {
        #[serde(rename = "play/state")]
        State,
        #[serde(rename = "play/pause")]
        Pause,
        #[serde(rename = "play/resume")]
        Resume,
        #[serde(rename = "play/step")]
        Step { steps: u32 },
        #[serde(rename = "play/capture")]
        Capture { view: String },
        #[serde(rename = "play/apply")]
        Apply { commands: Vec<String> },
        /// Asks what the person lends to no agent.
        #[serde(rename = "play/save")]
        Save,
        /// Crosses as the request of `editing` that it holds.
        #[serde(skip)]
        Edit { edit: Edit },
        /// Crosses as the request of the interface's family that it holds.
        #[serde(skip)]
        Interface { request: interface::Request },
    }

    /// A request of `editing`.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "method", content = "params")]
    pub(crate) enum Edit {
        #[serde(rename = "editing/undo")]
        Undo,
    }

    /// A reply of the tests' families.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "reply", rename_all = "snake_case")]
    pub(crate) enum Reply {
        Done,
        Failed {
            code: i64,
            message: String,
        },
        Image {
            width: u32,
            height: u32,
        },
        Report {
            text: String,
        },
        /// Crosses as the reply of the interface's family that it holds.
        #[serde(skip)]
        Interface {
            reply: interface::Reply,
        },
    }

    impl Reply {
        pub(crate) fn refused(message: impl Into<String>) -> Self {
            Self::Failed {
                code: Fault::REFUSED,
                message: message.into(),
            }
        }
    }

    /// An event of the tests' families.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "method", content = "params")]
    pub(crate) enum Event {
        #[serde(rename = "play/time")]
        Time(Time),
    }

    impl Event {
        pub(crate) const TIME: &'static str = "play/time";
    }

    /// How time stands, as [`Event::Time`] tells it.
    #[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
    pub(crate) struct Time {
        pub(crate) paused: bool,
        pub(crate) speed: f64,
        pub(crate) held: bool,
    }

    impl Families for Test {
        type Request = Request;
        type Reply = Reply;
        type Event = Event;

        const FAMILIES: &'static [(&'static str, u32, &'static [&'static str])] = &[
            ("play", 1, &["time"]),
            ("editing", 3, &[]),
            (interface::FAMILY, interface::VERSION, interface::EVENTS),
        ];

        fn read_request(family: &str, method: &str, params: Value) -> Result<Request, Fault> {
            match family {
                "editing" => {
                    uwui_agent::read_call(method, params).map(|edit| Request::Edit { edit })
                }
                interface::FAMILY => uwui_agent::read_call(method, params)
                    .map(|request| Request::Interface { request }),
                _ => uwui_agent::read_call(method, params),
            }
        }

        fn asks(request: &Request) -> Level {
            match request {
                Request::State => Level::Look,
                Request::Save => Level::Everything,
                Request::Interface { request } => request.asks(),
                _ => Level::Act,
            }
        }

        fn write_request(request: &Request) -> Result<(String, Value), ChannelError> {
            Ok(match request {
                Request::Edit { edit } => uwui_agent::call(edit)?,
                Request::Interface { .. } => {
                    return Err(ChannelError::Session(AgentError::Unwritable(
                        "a request of the interface's family is sent with `Client::send_call`"
                            .into(),
                    )));
                }
                request => uwui_agent::call(request)?,
            })
        }

        fn write_reply(reply: &Reply) -> Result<Result<Value, Fault>, AgentError> {
            Ok(match reply {
                Reply::Failed { code, message } => Err(Fault::new(*code, message.clone())),
                Reply::Interface { reply } => Ok(uwui_agent::write(reply)?),
                reply => Ok(uwui_agent::write(reply)?),
            })
        }

        fn reply_size(reply: &Reply) -> usize {
            match reply {
                Reply::Interface { reply } => uwui_agent::json_size(reply),
                reply => uwui_agent::json_size(reply),
            }
        }

        fn read_reply(outcome: Result<Value, Fault>) -> Result<Reply, ChannelError> {
            match outcome {
                Ok(value) => uwui_agent::read(value).map_err(|fault| {
                    ChannelError::Malformed(format!(
                        "a reply that does not read: {}",
                        fault.message
                    ))
                }),
                Err(fault) => Ok(Reply::Failed {
                    code: fault.code,
                    message: fault.message,
                }),
            }
        }

        fn write_event(event: &Event) -> Result<(String, Value), AgentError> {
            uwui_agent::call(event)
        }

        fn read_event(method: &str, params: Value) -> Result<Event, Fault> {
            uwui_agent::read_call(method, params)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program on uwui alone serves uwui's families: their requests, replies and faults read back
    /// as they were written, a request of another family refused.
    #[test]
    fn uwui_s_families_read_back_what_they_write() {
        assert_eq!(Uwui::families().len(), 2);
        assert_eq!(Uwui::events(), Vec::<String>::new());
        let requests: [(&str, Level, UwuiRequest); 2] = [
            (
                interface::FAMILY,
                Level::Look,
                interface::Request::CaptureElement {
                    element: "main/open".to_owned(),
                }
                .into(),
            ),
            (
                actions::FAMILY,
                Level::Act,
                actions::Request::Run {
                    name: "file.save".to_owned(),
                    arguments: Default::default(),
                    target: None,
                }
                .into(),
            ),
        ];
        for (family, asks, request) in requests {
            let (method, params) = Uwui::write_request(&request).expect("written");
            assert!(method.starts_with(family), "{method}");
            assert_eq!(Uwui::asks(&request), asks);
            let read = Uwui::read_request(family, &method, params.clone());
            assert_eq!(read, Ok(request));
            assert!(Uwui::read_request(family, "play/pause", params).is_err());
        }

        let actions = actions::Reply::Actions {
            actions: Vec::new(),
            next: None,
            undo: None,
            redo: None,
        };
        for reply in [
            Ok(interface::Reply::Done.into()),
            Ok(interface::Reply::Elements {
                elements: Vec::new(),
                next: None,
            }
            .into()),
            Ok(actions.into()),
            Ok(actions::Reply::ran(actions::GIVEN).into()),
            Err(Fault::new(Fault::REFUSED, "no")),
        ] {
            let written = Uwui::write_reply(&reply).expect("written");
            let read = Uwui::read_reply(written).expect("read");
            assert_eq!(read, reply);
        }
        assert!(Uwui::read_event("interface/none", Value::Null).is_err());
    }
}
