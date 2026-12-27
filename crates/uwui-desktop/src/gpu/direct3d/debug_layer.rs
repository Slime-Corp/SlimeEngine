//! Direct3D's debug layer and DXGI's, heard in a debug build where they are installed, by Windows'
//! optional feature "Graphics Tools": they check every call, and what they say goes to the program's
//! log. A release build does not look for them.
//!
//! They keep their messages, which are asked for after the calls that may bring some: the function of
//! ours that they could call instead is Windows 11's alone.

use std::sync::OnceLock;
#[cfg(test)]
use std::sync::atomic::{AtomicU32, Ordering};

use windows::Win32::Graphics::Direct3D12::{
    D3D12_MESSAGE, D3D12_MESSAGE_SEVERITY_ERROR, D3D12_MESSAGE_SEVERITY_WARNING,
    D3D12GetDebugInterface, ID3D12Debug, ID3D12Device, ID3D12InfoQueue,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_DEBUG_DXGI, DXGI_INFO_QUEUE_MESSAGE, DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR,
    DXGI_INFO_QUEUE_MESSAGE_SEVERITY_WARNING, DXGIGetDebugInterface1, IDXGIInfoQueue,
};
use windows::core::{Interface, Result};

/// Turns Direct3D's layer on for the devices opened from now on, if it is installed: whether it is.
/// Once for the program, at its first call, for a device already open would be removed.
pub(super) fn turned_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    cfg!(debug_assertions)
        && *ON.get_or_init(|| {
            let mut layer: Option<ID3D12Debug> = None;
            // SAFETY: the result is written for the call alone; an error says that the layer is not
            // installed.
            let found = unsafe { D3D12GetDebugInterface(&mut layer) };
            let (Ok(()), Some(layer)) = (found, layer) else {
                return false;
            };
            // SAFETY: the layer is live, and uwui has opened no device yet.
            unsafe { layer.EnableDebugLayer() };
            tracing::info!("Direct3D's debug layer checks every call");
            true
        })
}

/// Where DXGI's layer speaks, if it is installed, in a debug build.
pub(super) fn of_dxgi() -> Option<IDXGIInfoQueue> {
    if !turned_on() {
        return None;
    }
    // SAFETY: the call gives an object to its one owner, or an error where the layer is not installed.
    unsafe { DXGIGetDebugInterface1(0) }.ok()
}

/// What the two layers have to say; nothing where they are not installed.
pub(super) struct Messages {
    direct3d: Option<ID3D12InfoQueue>,
    dxgi: Option<IDXGIInfoQueue>,
}

/// How many warnings and errors were told to the tests, which open one device at a time.
#[cfg(test)]
pub(super) static TOLD: AtomicU32 = AtomicU32::new(0);

impl Messages {
    /// The messages of `device`, and DXGI's.
    pub(super) fn of(device: &ID3D12Device) -> Self {
        Self {
            // The device answers for this interface where the layer is on alone.
            direct3d: turned_on().then(|| device.cast().ok()).flatten(),
            dxgi: of_dxgi(),
        }
    }

    /// Tells the log the warnings and the errors that the layers said since the last call.
    pub(super) fn tell(&self) {
        if let Some(messages) = &self.direct3d {
            // SAFETY: the messages are live, as in the calls below.
            for index in 0..unsafe { messages.GetNumStoredMessages() } {
                let read = whole(|message: Option<*mut D3D12_MESSAGE>, length| {
                    // SAFETY: the message is null, or a buffer of the length given.
                    unsafe { messages.GetMessage(index, message, length) }
                });
                let Some(message) = &read else { continue };
                // SAFETY: Direct3D wrote the message whole.
                let message = unsafe { &*message.as_ptr().cast::<D3D12_MESSAGE>() };
                // From the gravest on; what is below a warning tells of objects made and destroyed.
                if message.Severity.0 <= D3D12_MESSAGE_SEVERITY_WARNING.0 {
                    // SAFETY: the text lies in the message's buffer, as long as it says.
                    let text = unsafe { text(message.pDescription, message.DescriptionByteLength) };
                    let error = message.Severity.0 <= D3D12_MESSAGE_SEVERITY_ERROR.0;
                    told("Direct3D", error, message.ID.0, &text);
                }
            }
            // SAFETY: as above.
            unsafe { messages.ClearStoredMessages() };
        }
        if let Some(messages) = &self.dxgi {
            // SAFETY: the messages are live, as in the calls below.
            for index in 0..unsafe { messages.GetNumStoredMessages(DXGI_DEBUG_DXGI) } {
                let read = whole(|message: Option<*mut DXGI_INFO_QUEUE_MESSAGE>, length| {
                    // SAFETY: the message is null, or a buffer of the length given.
                    unsafe { messages.GetMessage(DXGI_DEBUG_DXGI, index, message, length) }
                });
                let Some(message) = &read else { continue };
                // SAFETY: DXGI wrote the message whole.
                let message = unsafe { &*message.as_ptr().cast::<DXGI_INFO_QUEUE_MESSAGE>() };
                if message.Severity.0 <= DXGI_INFO_QUEUE_MESSAGE_SEVERITY_WARNING.0 {
                    // SAFETY: the text lies in the message's buffer, as long as it says.
                    let text = unsafe { text(message.pDescription, message.DescriptionByteLength) };
                    let error = message.Severity.0 <= DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR.0;
                    told("DXGI", error, message.ID, &text);
                }
            }
            // SAFETY: as above.
            unsafe { messages.ClearStoredMessages(DXGI_DEBUG_DXGI) };
        }
    }
}

/// Tells the log the message `number` of the layer of the interface `of`.
fn told(of: &str, error: bool, number: i32, text: &str) {
    #[cfg(test)]
    {
        TOLD.fetch_add(1, Ordering::Relaxed);
        eprintln!("{of}'s debug layer says: #{number}: {text}");
    }
    if error {
        tracing::error!("{of}'s debug layer says: #{number}: {text}");
    } else {
        tracing::warn!("{of}'s debug layer says: #{number}: {text}");
    }
}

/// The message that `read` writes, given none for its length alone, then a buffer that holds it, aligned
/// for its structure; none where it cannot be read.
fn whole<M>(read: impl Fn(Option<*mut M>, *mut usize) -> Result<()>) -> Option<Vec<u64>> {
    const { assert!(align_of::<M>() <= align_of::<u64>()) };
    let mut length = 0;
    read(None, &mut length).ok()?;
    let mut buffer = vec![
        0_u64;
        length
            .div_ceil(size_of::<u64>())
            .max(size_of::<M>().div_ceil(8))
    ];
    read(Some(buffer.as_mut_ptr().cast()), &mut length).ok()?;
    Some(buffer)
}

/// The text of a message, of `length` bytes, the nul at its end among them.
///
/// # Safety
///
/// `text` points to `length` bytes, live for the call, unless `length` is 0.
unsafe fn text(text: *const u8, length: usize) -> String {
    if length == 0 {
        return String::new();
    }
    // SAFETY: the caller's word.
    let bytes = unsafe { std::slice::from_raw_parts(text, length) };
    String::from_utf8_lossy(bytes)
        .trim_end_matches('\0')
        .to_owned()
}
