//! The images that the tests read back from their targets, on every graphics interface alike, and
//! how a test takes what a native one answers at once.

#[cfg(not(target_family = "wasm"))]
use std::pin::pin;
#[cfg(not(target_family = "wasm"))]
use std::task::{Context, Poll, Waker};

/// What `future` gives, which a native interface has before it is first polled.
#[cfg(not(target_family = "wasm"))]
pub fn now<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a native interface answers a request at once"),
    }
}

/// An image read back from a target of floats: four channels a pixel, rows from the top.
pub struct FloatImage {
    pub width: u32,
    pub pixels: Vec<f32>,
}

/// An image read back from a target of bytes: four channels a pixel, rows from the top.
pub struct Image {
    pub pixels: Vec<u8>,
}

/// The IEEE 754 binary16 values that `bytes` hold, little-endian.
pub fn f16s(bytes: &[u8]) -> Vec<f32> {
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&half| f16_to_f32(u16::from_le_bytes(half)))
        .collect()
}

/// `half`, an IEEE 754 binary16 value, as an `f32`.
fn f16_to_f32(half: u16) -> f32 {
    let sign = if half & 0x8000 == 0 { 1.0 } else { -1.0 };
    let exponent = i32::from((half >> 10) & 0x1f);
    let fraction = f32::from(half & 0x3ff);
    sign * match exponent {
        0 => fraction * 2f32.powi(-24),
        31 if fraction == 0.0 => f32::INFINITY,
        31 => f32::NAN,
        _ => (1.0 + fraction / 1024.0) * 2f32.powi(exponent - 15),
    }
}
