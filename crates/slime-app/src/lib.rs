#![doc = include_str!("../README.md")]

#[cfg(feature = "accessibility")]
mod accessibility;
mod app;
#[cfg(feature = "development")]
mod channel;
mod context;
mod controls;
mod crashes;
mod diagnostics;
mod drawing;
mod editing;
mod error;
mod game;
mod host_clock;
mod interface;
mod kept_lines;
#[cfg(feature = "development")]
mod log_lines;
#[cfg(all(
    any(target_os = "linux", windows),
    target_arch = "x86_64",
    target_feature = "avx2"
))]
mod processor;
mod runs;
mod signal;
mod trace;
mod windowed;

#[cfg(feature = "development")]
pub use app::run_editor;
pub use app::{AppConfig, run};
pub use context::Context;
pub use controls::{Button, Controls};
pub use crashes::{CrashReports, keep_crash_reports};
pub use diagnostics::{DEFAULT_LOG_FILTER, LOG_ENV_VAR, init_diagnostics, since_start};
pub use drawing::{InterfaceImage, InterfaceRenderer};
#[cfg(feature = "development")]
pub use editing::Editing;
pub use error::RunError;
pub use game::{PickAnswer, Presentation, Reflected, ShownView};
/// The interface's crates, given again: a game takes them from here, never by a dependency of its own,
/// since a second copy, from another commit, would be of other types
/// (`docs/rules/engine/following.md`).
pub use {uwui, uwui_render};

/// What a game names of its simulation's host, so that its rules and its program use one crate.
pub use slime_sim::{
    Action, AppError, Arrival, Arrivals, Control, Ending, GameCommand, Host, HostConfig, Input,
    InputChange, InputQueue, MAX_ARRIVALS, MAX_COMMANDS, QueueFull, Refused, RunCommand,
    Simulation, SimulationContext, StepContext, Stopper, Waker, error_chain, time,
};
pub use trace::TRACE_ENV_VAR;

/// Which types may cross threads (`docs/rules/engine/threads.md`): checked when the tests are
/// compiled.
#[cfg(test)]
mod threads {
    use super::*;

    fn send_and_sync<T: Send + Sync>() {}

    #[test]
    fn a_runs_context_and_the_errors_can_be_shared_between_threads() {
        send_and_sync::<Context<'_>>();
        send_and_sync::<AppConfig>();
        send_and_sync::<RunError>();
        send_and_sync::<InterfaceRenderer>();
    }
}
