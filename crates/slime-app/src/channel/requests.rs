//! What a request does, by which the channel tells when to answer it and to whom it is refused.

use slime_channel::{Edit, Level, Request, interface};

/// What `edit` does to an editor, as the log says it: none when it only reads.
pub(super) fn edited(edit: &Edit) -> Option<String> {
    Some(match edit {
        Edit::Step { commands, .. } => format!("made a step of {} commands", commands.len()),
        Edit::Undo => "undid a step".to_owned(),
        Edit::Redo => "did a step again".to_owned(),
        Edit::Select { selection } => format!("selected {} entities", selection.len()),
        Edit::Write => "wrote the level".to_owned(),
        Edit::Propose { commands, .. } => {
            format!("proposed a step of {} commands", commands.len())
        }
        Edit::History | Edit::Journal { .. } | Edit::Played | Edit::Proposal { .. } => return None,
    })
}

/// Whether `edit` waits for a change rather than being answered at once: a page of the journal or a
/// proposal with `wait`, which [`Editing::wait`](crate::Editing::wait) answers.
pub(super) fn waits(edit: &Edit) -> bool {
    matches!(
        edit,
        Edit::Journal { wait: true, .. } | Edit::Proposal { wait: true, .. }
    )
}

/// Whether `request` is a capture, which waits for the frame's image in a windowed run.
pub(super) fn is_capture(request: &Request) -> bool {
    matches!(
        request,
        Request::Capture { .. }
            | Request::Interface {
                request: interface::Request::CaptureElement { .. }
            }
    )
}

/// Whether `request` changes an editor's level or what it selects, which waits while its simulation
/// says so ([`Editing::edits_wait`](crate::Editing::edits_wait)): an editor's requests, but those
/// that only read, and the values set and commands applied, which an editor makes steps of.
pub(super) fn changes_an_editor(request: &Request) -> bool {
    match request {
        Request::Edit { edit } => edited(edit).is_some(),
        Request::SetProperty { .. } | Request::Apply { .. } => true,
        // What an editor's action changes is known once it ran: each waits.
        Request::Actions { request } => request.asks() != Level::Look,
        Request::State
        | Request::Pause
        | Request::Resume
        | Request::Step { .. }
        | Request::Speed { .. }
        | Request::Stop
        | Request::Minimize
        | Request::LimitAgent { .. }
        | Request::Entities { .. }
        | Request::Entity { .. }
        | Request::Press { .. }
        | Request::Release { .. }
        | Request::Report { .. }
        | Request::SetViewSettings { .. }
        | Request::Capture { .. }
        | Request::Interface { .. }
        | Request::Pick { .. }
        | Request::Logs { .. }
        | Request::Save { .. }
        | Request::Load { .. } => false,
    }
}

/// Whether `request` changes what the person looks at: an editor's level or what it selects, or the
/// world.
pub(super) fn changes_what_shows(request: &Request) -> bool {
    changes_an_editor(request) || changes_the_world(request)
}

/// Whether `request`, other than those of [`changes_an_editor`], makes the world go on or replaces it,
/// or changes how it shows.
fn changes_the_world(request: &Request) -> bool {
    matches!(
        request,
        Request::Resume
            | Request::Step { .. }
            | Request::Speed { .. }
            | Request::Load { .. }
            | Request::SetViewSettings { .. }
    )
}

/// Whether what `request` does is for another frame to follow, which a run at rest runs then: game
/// time, whose steps are the next frame's, and what the updates, which ran before the tools' turn,
/// read, the world and the interface.
pub(super) fn asks_a_frame(request: &Request) -> bool {
    match request {
        Request::Pause
        | Request::Resume
        | Request::Step { .. }
        | Request::Speed { .. }
        | Request::Load { .. } => true,
        Request::Interface { request } => request.asks() != Level::Look,
        Request::Edit { .. }
        | Request::SetProperty { .. }
        | Request::Apply { .. }
        | Request::Actions { .. } => changes_an_editor(request),
        Request::State
        | Request::Stop
        | Request::Minimize
        | Request::LimitAgent { .. }
        | Request::Entities { .. }
        | Request::Entity { .. }
        | Request::Press { .. }
        | Request::Release { .. }
        | Request::Report { .. }
        | Request::SetViewSettings { .. }
        | Request::Capture { .. }
        | Request::Pick { .. }
        | Request::Logs { .. }
        | Request::Save { .. } => false,
    }
}
