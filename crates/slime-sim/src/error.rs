//! An error told whole, its causes with it.

/// The message of `error` followed by the message of each of its causes in turn, as
/// [`std::error::Error::source`] gives them, joined by `": "`: "error: cause: cause of cause".
///
/// An error's own message is its most general one, and by convention does not repeat its causes,
/// which often say what to do (no GPU adapter, a missing file). Some errors write their cause into
/// their message all the same, as a cooked file's errors write what is wrong with it after its
/// path: a cause that the chain already holds is not written again. `slime_app::run` logs a
/// failed run with this message; whatever drives a host itself logs its errors with it too.
///
/// ```
/// use slime_sim::error_chain;
/// use slime_world::{DocumentError, World};
///
/// let refused = World::about("not a save").expect_err("not a document");
/// assert!(matches!(refused, DocumentError::Read(_)));
/// assert!(error_chain(&refused).starts_with(&refused.to_string()));
/// let missing = std::io::Error::other("the save file is missing");
/// assert_eq!(error_chain(&missing), "the save file is missing");
/// ```
pub fn error_chain(error: &dyn std::error::Error) -> String {
    let mut chain = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        let message = cause.to_string();
        if !chain.contains(&message) {
            chain.push_str(": ");
            chain.push_str(&message);
        }
        source = cause.source();
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An error that writes its cause into its own message too, as a cooked file's errors do.
    #[derive(Debug, thiserror::Error)]
    #[error("cooked/a.mesh: {source}")]
    struct Damaged {
        source: std::io::Error,
    }

    #[derive(Debug, thiserror::Error)]
    #[error("the run stopped")]
    struct Stopped(#[source] Damaged);

    #[test]
    fn a_cause_that_an_error_writes_into_its_message_is_not_written_again() {
        let damaged = || Damaged {
            source: std::io::Error::other("a text is not UTF-8"),
        };
        assert_eq!(
            error_chain(&damaged()),
            "cooked/a.mesh: a text is not UTF-8"
        );
        assert_eq!(
            error_chain(&Stopped(damaged())),
            "the run stopped: cooked/a.mesh: a text is not UTF-8"
        );
    }
}
