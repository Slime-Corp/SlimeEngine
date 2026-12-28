//! How a host takes the requests that wait at each of its turns, within a budget of time.

use std::time::{Duration, Instant};

use uwui_agent::Fault;

use crate::listener::MAX_WAITS;

/// Takes the requests that `round` gives, a round at a time ([`Listener::round`]), and hands each
/// to `handle` with its share of what is left of `budget`, parted among the round's requests, until
/// a round comes empty or `budget` has passed since the first began: at least one round, whatever
/// its cost. A host calls it at each of its turns, on `context`, what holds its listener; what is
/// left waits for the next ([`Listener::waiting`]).
///
/// [`Listener::round`]: crate::Listener::round
/// [`Listener::waiting`]: crate::Listener::waiting
pub fn in_rounds<C, T>(
    context: &mut C,
    budget: Duration,
    round: impl FnMut(&mut C) -> Vec<T>,
    handle: impl FnMut(&mut C, T, Duration),
) {
    in_rounds_by(context, budget, Instant::now, round, handle);
}

/// [`in_rounds`], by the clock `now`.
fn in_rounds_by<C, T>(
    context: &mut C,
    budget: Duration,
    mut now: impl FnMut() -> Instant,
    mut round: impl FnMut(&mut C) -> Vec<T>,
    mut handle: impl FnMut(&mut C, T, Duration),
) {
    let started = now();
    let mut left = budget;
    loop {
        let taken = round(context);
        if taken.is_empty() {
            return;
        }
        let share = left / u32::try_from(taken.len()).unwrap_or(u32::MAX);
        for one in taken {
            handle(context, one, share);
        }
        let spent = now().saturating_duration_since(started);
        if spent >= budget {
            return;
        }
        left = budget - spent;
    }
}

/// Whether `share` of time has passed since now, as what builds a page of a list asks it: the share
/// that [`in_rounds`] gives a request.
pub fn within(share: Duration) -> impl FnMut() -> bool {
    let until = Instant::now() + share;
    move || Instant::now() >= until
}

/// The refusal of a request that waits on a connection that holds [`MAX_WAITS`] already.
pub fn busy() -> Fault {
    Fault::new(
        Fault::BUSY,
        format!(
            "the connection holds {MAX_WAITS} requests that wait already: cancel one, or wait \
             for its answer"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The requests of a turn: one round at least, whatever it costs, then rounds until
    /// the budget passed, the rest left for the next turn.
    #[test]
    fn a_turn_takes_one_round_at_least_then_rounds_within_its_budget() {
        // Three connections with three requests each, a round taking one of each.
        let take = |queues: &mut Vec<Vec<u32>>| -> Vec<u32> {
            queues.iter_mut().filter_map(|queue| queue.pop()).collect()
        };
        let start = Instant::now();
        let run = |step: Duration| {
            let mut queues = vec![vec![1, 2, 3]; 3];
            let mut handled = Vec::new();
            let mut shares = Vec::new();
            let mut ticks = 0_u32;
            // Each reading of the clock, a step later.
            let clock = || {
                ticks += 1;
                start + step * ticks
            };
            in_rounds_by(
                &mut queues,
                Duration::from_millis(1),
                clock,
                take,
                |_, request, share| {
                    handled.push(request);
                    shares.push(share);
                },
            );
            let third = Duration::from_millis(1) / 3;
            // The first round's requests share the budget; a later round's, what is left of it.
            assert_eq!(shares[..3], [third; 3]);
            let left = Duration::from_millis(1).saturating_sub(step);
            assert!(
                shares[3..].iter().all(|&share| share == left / 3),
                "{shares:?}"
            );
            (handled.len(), queues.iter().map(Vec::len).sum::<usize>())
        };
        assert_eq!(
            run(Duration::from_secs(1)),
            (3, 6),
            "a round past the budget, then none"
        );
        assert_eq!(
            run(Duration::from_micros(600)),
            (6, 3),
            "two rounds, the second ending past the budget"
        );
        assert_eq!(run(Duration::ZERO), (9, 0), "every round within it");
    }
}
