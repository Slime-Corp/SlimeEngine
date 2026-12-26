#![doc = include_str!("../README.md")]
// A public enumeration may gain cases without breaking a program; one closed by nature says why
// it is not marked (ADR-0282).
#![warn(clippy::exhaustive_enums)]

pub mod actions;
mod consent;
pub mod description;
mod error;
pub mod interface;
mod message;
pub mod page;
mod session;
mod typed;

pub use consent::{Admission, Agent, Attached, Author, Decision, Door, Level, Proof};
pub use error::AgentError;
pub use message::{Fault, Frame, Limits, MAX_EXACT_INTEGER, Message, Reader, encode};
/// The JSON that a message holds, which a family reads into its own types.
pub use serde_json::Value;
pub use session::{
    CANCEL, Family, FromProgram, FromTool, HELLO, Hello, InFlight, Named, ProgramSession, Refusal,
    SUBSCRIBE, ToolSession, UNSUBSCRIBE, Welcome,
};
pub use typed::{call, json_size, read, read_call, write};

/// The version of the core: its session and its messages' envelope. A family's own messages have
/// their own versions ([`Family`]). A tool and a program of other versions of the core refuse each
/// other at the hello, rather than misread each other. Its messages' description holds it to its
/// version, as a family's ([`description`]).
pub const CORE_VERSION: u32 = 2;

#[cfg(test)]
mod described_tests;

/// Which types may cross threads: checked when the tests are compiled.
#[cfg(test)]
mod threads {
    use super::*;

    fn send_and_sync<T: Send + Sync>() {}

    #[test]
    fn the_core_s_types_cross_threads() {
        send_and_sync::<Message>();
        send_and_sync::<Frame>();
        send_and_sync::<Reader>();
        send_and_sync::<ProgramSession>();
        send_and_sync::<ToolSession>();
        send_and_sync::<AgentError>();
        send_and_sync::<Door>();
        send_and_sync::<Author>();
    }
}
