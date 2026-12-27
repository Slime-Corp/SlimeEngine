//! What the interfaces' drawing is lent of the engine's GPU, and the error scopes in which it checks
//! what it creates (`docs/adr/0244-the-engine-lends-its-device-through-a-guarded-door.md`).

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use slime_gfx::{GfxError, wgpu};

/// What a draw records with: the device, its queue, and the encoder that the draw records its pass
/// into and that whoever lends it submits. The renderers keep none of them from one draw to the next.
///
/// What the queue writes reaches the GPU before the next submission: the encoder is submitted before
/// the renderer that recorded into it draws again, or the second draw overwrites what the first one's
/// pass reads.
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
/// returns what it created, or [`GfxError::OutOfMemory`] if memory ran out. A scope of its own, so
/// that the door's does not take this error for one of its own.
pub fn within_memory<T>(
    device: &wgpu::Device,
    label: &str,
    create: impl FnOnce() -> T,
) -> Result<T, GfxError> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let created = create();
    match answer(scope.pop()) {
        None => Ok(created),
        Some(_) => Err(GfxError::OutOfMemory {
            label: label.to_owned(),
        }),
    }
}

/// Runs `create` inside error scopes of validation and of internal errors, and returns what it
/// created with the error that either caught: a shader that does not compile, or a pipeline that
/// wgpu or Direct3D 12's compiler refuses.
pub fn within_checks<T>(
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

/// What an error scope caught, read at once: on a native interface, wgpu answers before the call
/// returns.
fn answer(popped: impl Future<Output = Option<wgpu::Error>>) -> Option<wgpu::Error> {
    match pin!(popped).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(error) => error,
        Poll::Pending => panic!("wgpu answers a scope of errors at once"),
    }
}
