//! What the status bar says.

use crate::shared::State;

/// The texts of the status bar, each with its key: the level's file, the steps that it does not
/// hold, and what is selected; the steps proposed, unless `viewports_show`; and the speed of
/// `flight`, while a camera flies.
pub(super) fn status(
    shared: &State,
    viewports_show: bool,
    flight: Option<f64>,
) -> Vec<(&'static str, String)> {
    let level = shared.level.as_deref().map_or_else(
        || "no level".to_owned(),
        |level| level.display().to_string(),
    );
    let mut status = vec![
        ("level", level),
        ("unwritten", steps_not_written(shared.unwritten)),
        (
            "selected",
            match shared.selection.len() {
                0 => "nothing selected".to_owned(),
                1 => "1 entity selected".to_owned(),
                count => format!("{count} entities selected"),
            },
        ),
    ];
    // Said where the viewports do not show, whose foot holds the bar that answers it.
    if !viewports_show && let Some(proposal) = &shared.proposal {
        let text = match proposal.after + 1 {
            1 => "1 step proposed".to_owned(),
            count => format!("{count} steps proposed"),
        };
        status.push(("proposals", text));
    }
    if let Some(speed) = flight {
        status.push(("flying", flying(speed)));
    }
    status
}

/// The speed at which a viewport flies, in metres per second, as the status bar says it.
fn flying(speed: f64) -> String {
    if speed < 10.0 {
        format!("flying at {speed:.1} m/s")
    } else {
        format!("flying at {speed:.0} m/s")
    }
}

/// How many steps the level's file does not hold, as the status bar and the title say it.
pub(super) fn steps_not_written(count: usize) -> String {
    match count {
        0 => "all written".to_owned(),
        1 => "1 step not written".to_owned(),
        count => format!("{count} steps not written"),
    }
}
