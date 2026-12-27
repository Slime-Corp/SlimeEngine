//! What `uwui-render` is given of its host's GPU through wgpu, and the error scopes in which it
//! checks what it creates (`docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md`).

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use crate::error::Error;

/// What a draw records with: its host's wgpu device, its queue, and the encoder that the draw
/// records its pass into and that the host submits, as egui-wgpu takes them. The renderer keeps
/// none of them from one draw to the next.
///
/// What the queue writes reaches the GPU before the next submission: the host submits the encoder
/// before the renderer that recorded into it draws again, or the second draw overwrites what the
/// first one's pass reads.
#[derive(Debug)]
pub struct DrawContext<'a> {
    /// The device.
    pub device: &'a wgpu::Device,
    /// Its queue, which writes the items, the glyphs and the frame's size.
    pub queue: &'a wgpu::Queue,
    /// The encoder that the draw records into.
    pub encoder: &'a mut wgpu::CommandEncoder,
}

/// Runs `create`, which creates the GPU objects of `label`, inside an error scope of memory, and
/// returns what it created, or [`Error::OutOfMemory`] if memory ran out. A scope of its own, so
/// that a host's scope does not take this error for one of its own.
pub(crate) fn within_memory<T>(
    device: &wgpu::Device,
    label: &str,
    create: impl FnOnce() -> T,
) -> Result<T, Error> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let created = create();
    match answer(scope.pop()) {
        None => Ok(created),
        Some(_) => Err(Error::OutOfMemory {
            label: label.to_owned(),
        }),
    }
}

/// Runs `create` inside error scopes of validation and of internal errors, and returns what it
/// created with the error that either caught: a shader that does not compile, or a pipeline that
/// wgpu or Direct3D 12's compiler refuses.
pub(crate) fn within_checks<T>(
    device: &wgpu::Device,
    create: impl FnOnce() -> T,
) -> (T, Option<wgpu::Error>) {
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let created = create();
    // Scopes are popped in the reverse order of their pushes.
    let internal = answer(internal.pop());
    let validation = answer(validation.pop());
    (created, internal.or(validation))
}

/// What an error scope caught, read at once: on Vulkan, Direct3D 12 and Metal, wgpu answers
/// before the call returns. On the web, it answers later: the error is not known, and none is
/// returned (`docs/debt.md`).
fn answer(popped: impl Future<Output = Option<wgpu::Error>>) -> Option<wgpu::Error> {
    match pin!(popped).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(error) => error,
        Poll::Pending => None,
    }
}
