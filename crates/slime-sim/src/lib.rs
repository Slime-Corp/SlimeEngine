#![doc = include_str!("../README.md")]

mod command;
mod control;
mod error;
mod host;
mod input;
mod simulation;
pub mod time;
mod wake;

pub use command::{Arrival, Arrivals, GameCommand, MAX_ARRIVALS, Refused, RunCommand};
pub use control::{Control, Ending, MAX_COMMANDS, QueueFull};
pub use error::error_chain;
pub use host::{Host, HostConfig, SimulationContext, StepContext};
pub use input::{Action, Input, InputChange, InputQueue};
pub use simulation::{AppError, Simulation};
pub use wake::{Stopper, Waker};

/// Which types may cross threads (`docs/rules/engine/threads.md`): checked when the tests are
/// compiled.
#[cfg(test)]
mod threads {
    use super::*;

    fn send_and_sync<T: Send + Sync>() {}

    #[test]
    fn a_run_and_what_acts_on_it_can_be_shared_between_threads() {
        send_and_sync::<Host>();
        send_and_sync::<Control>();
        send_and_sync::<Input>();
        send_and_sync::<Waker>();
        send_and_sync::<Stopper>();
        send_and_sync::<QueueFull>();
        send_and_sync::<Arrivals>();
    }
}
