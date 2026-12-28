#![doc = include_str!("../README.md")]
// A public enumeration may gain cases without breaking a program; one closed by nature says why
// it is not marked (ADR-0282).
#![warn(clippy::exhaustive_enums)]

mod address;
mod client;
mod error;
mod families;
mod grants;
mod listener;
mod rounds;
mod sys;
mod token;
mod wire;

pub use address::{Address, Found, find};
pub use client::{Canceller, Client, Launched, Notice, Outcome, Pending, launch, launch_unless};
pub use error::ChannelError;
pub use families::{Families, NoEvent, Uwui, UwuiReply, UwuiRequest};
pub use grants::{GRANTS_VERSION, Granted, Grants, KEYS_VERSION, Keys, MAX_GRANTS};
pub use listener::{Incoming, Listener, MAX_WAITS, not_allowed};
pub use rounds::{busy, in_rounds, within};
pub use token::Token;
pub use wire::why;

/// The environment variable that gives a program its token: a program started without it listens
/// to no tool that started it. A program started with it ends once its standard input closes, but
/// when that input is a terminal: the tool that started it holds a pipe there ([`launch`]), so that
/// a tool that ends, crashed or not, leaves no program behind. Whoever starts a program with a
/// token without `launch` holds such a pipe too: an input that is empty or missing, as `/dev/null`,
/// ends the program at once. The host, not this crate, reads it and keeps that rule.
pub const TOKEN_ENV_VAR: &str = "UWUI_AGENT_TOKEN";

/// The environment variable by which the person turns a program's listening on as it starts:
/// [`AGENTS_LISTEN`], `UWUI_AGENTS=listen`, opens its door to agents that the person allows. A
/// program removes it from the environment of the programs that it starts, as [`launch`] does,
/// so that each listens only where the person turned it on. The host, not this crate, reads it
/// (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
pub const AGENTS_ENV_VAR: &str = "UWUI_AGENTS";

/// The value of [`AGENTS_ENV_VAR`] that turns listening on.
pub const AGENTS_LISTEN: &str = "listen";

/// What a program writes on its standard output, followed by the address it listens at and the
/// end of the line, once it listens: `uwui-agent-channel /run/user/1000/uwui-agents/game-4242.sock`.
pub const ANNOUNCEMENT: &str = "uwui-agent-channel ";

/// Locks `mutex`, through a panic of another thread that held it: what it guards stays whole, each
/// change being made under the lock in one step.
pub(crate) fn locked<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Waits on `condition` with `guard`, as [`locked`] does through a panic of another thread.
pub(crate) fn waited<'a, T>(
    condition: &std::sync::Condvar,
    guard: std::sync::MutexGuard<'a, T>,
) -> std::sync::MutexGuard<'a, T> {
    condition
        .wait(guard)
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Which types may cross threads (`docs/rules/engine/threads.md`): checked when the tests are
/// compiled, for the tests' families.
#[cfg(test)]
mod threads {
    use super::*;
    use crate::families::testing::Test;

    fn send_and_sync<T: Send + Sync>() {}

    fn send<T: Send>() {}

    #[test]
    fn the_channel_s_types_cross_threads() {
        send_and_sync::<Token>();
        send_and_sync::<Address>();
        send_and_sync::<ChannelError>();
        send_and_sync::<Listener<Test>>();
        send_and_sync::<Incoming<Test>>();
        send::<Pending<Test>>();
        send_and_sync::<Canceller>();
        send_and_sync::<Client<Test>>();
    }
}
