//! The log's lines, formatted once more for those who keep them: the tools that read them through
//! the development channel ([`crate::log_lines`]), and the report of a crash ([`crate::crashes`]).

use std::io;
use std::sync::atomic::{AtomicU8, Ordering};

use tracing::{Metadata, Subscriber};
use tracing_subscriber::filter::{FilterExt as _, LevelFilter, filter_fn};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::Filter;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{EnvFilter, Layer};

/// Who keeps the lines, a bit each.
#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub(crate) enum Keeper {
    /// The tools, in memory.
    #[cfg(feature = "development")]
    Tools = 1,
    /// The report of a crash, in the run's files.
    Crashes = 2,
}

/// Those who keep the lines now, none at the start: each event is formatted once more for them.
static KEEPERS: AtomicU8 = AtomicU8::new(0);

/// Whether `keeper` keeps the lines.
fn keeps(keeper: Keeper) -> bool {
    KEEPERS.load(Ordering::Relaxed) & keeper as u8 != 0
}

/// Gives `keeper` the log's lines from now on.
pub(crate) fn keep_for(keeper: Keeper) {
    if KEEPERS.fetch_or(keeper as u8, Ordering::Relaxed) == 0 {
        // Each place that logs remembers which layers take its events.
        tracing::callsite::rebuild_interest_cache();
    }
}

/// The layer that gives the lines that `filter` lets through to those who keep them.
pub(crate) fn layer<S>(filter: EnvFilter) -> impl Layer<S>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    // Told on, or the libraries would make each of their most verbose records for it to be dropped.
    let most = Filter::<S>::max_level_hint(&filter).unwrap_or(LevelFilter::TRACE);
    let kept = move |of: &Metadata<'_>| *of.level() <= most && KEEPERS.load(Ordering::Relaxed) != 0;
    let keeping = filter_fn(kept).with_max_level_hint(most);
    tracing_subscriber::fmt::layer()
        .with_writer(Kept)
        .with_ansi(false)
        .without_time()
        .log_internal_errors(false)
        .with_filter(keeping.and(filter))
}

/// What the log's layer writes its events into, to keep them.
struct Kept;

/// One event, as the log formats it, given once it is written whole.
struct Event(Vec<u8>);

impl<'a> MakeWriter<'a> for Kept {
    type Writer = Event;

    fn make_writer(&'a self) -> Self::Writer {
        Event(Vec::new())
    }
}

impl io::Write for Event {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        let text = String::from_utf8_lossy(&self.0);
        #[cfg(feature = "development")]
        if keeps(Keeper::Tools) {
            crate::log_lines::keep(&text);
        }
        if keeps(Keeper::Crashes) {
            crate::crashes::keep_log(&text);
        }
    }
}
