//! A device that stands in for Direct3D's own, between a renderer and the driver: it counts the calls
//! of the renderer that may fail and the objects that it made and did not release, and refuses its
//! calls from one on, with any answer, so that each refusal is tested without a driver that gives it.
//!
//! Only the calls that the renderer makes are there: another one stops the program. Those that a
//! resource answers, `Map` alone among them that may fail, go to the driver's own.
//!
//! What it counts is the program's: one device is open at a time (`on_d3d12.rs`).

#![expect(
    unsafe_code,
    non_snake_case,
    reason = "the functions are Direct3D's, by its names, called through its tables"
)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use windows::Win32::Foundation::{E_NOINTERFACE, S_OK};
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::{GUID, HRESULT, IUnknown, IUnknown_Vtbl, Interface};

struct State {
    /// The calls that could fail, since they were last [taken](take_calls).
    calls: Vec<&'static str>,
    /// How many calls are still let through, then what the next ones answer.
    refusal: Option<(usize, HRESULT)>,
}

static STATE: Mutex<State> = Mutex::new(State {
    calls: Vec::new(),
    refusal: None,
});

/// The objects made and not destroyed: a [`Token`] each, that Direct3D may release on any thread.
static LIVE: AtomicUsize = AtomicUsize::new(0);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The calls that could fail since the last time they were taken, by their names.
pub fn take_calls() -> Vec<&'static str> {
    std::mem::take(&mut state().calls)
}

/// Lets the next `through` calls that can fail do so by themselves, then answers `result` to all.
pub fn refuse_after(through: usize, result: HRESULT) {
    state().refusal = Some((through, result));
}

/// Refuses no call anymore.
pub fn refuse_none() {
    state().refusal = None;
}

/// How many objects were made and not destroyed.
pub fn live() -> usize {
    LIVE.load(Ordering::SeqCst)
}

/// Counts the call `name`, and gives what it answers if it is refused.
fn refused(name: &'static str) -> Option<HRESULT> {
    let mut state = state();
    state.calls.push(name);
    let (through, result) = state.refusal?;
    if through == 0 {
        return Some(result);
    }
    state.refusal = Some((through - 1, result));
    None
}

/// The device that stands in for `own`, whose references are its own.
pub fn stand_in(own: &ID3D12Device) -> ID3D12Device {
    *state() = State {
        calls: Vec::new(),
        refusal: None,
    };
    LIVE.store(0, Ordering::SeqCst);
    let device = Box::new(StandIn {
        table: Box::new(table()),
        references: AtomicU32::new(1),
        own: own.clone(),
    });
    // SAFETY: the pointer is that of an object whose first field points to a table of the interface's
    // functions, each of which takes such an object; its one reference goes to the interface.
    unsafe { ID3D12Device::from_raw(Box::into_raw(device).cast()) }
}

/// The device that stands in, as an interface's pointer finds it: its table first.
#[repr(C)]
struct StandIn {
    table: Box<ID3D12Device_Vtbl>,
    references: AtomicU32,
    own: ID3D12Device,
}

/// The driver's device behind `this`.
///
/// # Safety
///
/// `this` is a live [`StandIn`]'s, for as long as the reference given is used.
unsafe fn own<'a>(this: *mut c_void) -> &'a ID3D12Device {
    // SAFETY: the caller's word.
    unsafe { &(*this.cast::<StandIn>()).own }
}

/// The functions of [`StandIn`].
fn table() -> ID3D12Device_Vtbl {
    const FUNCTIONS: usize = size_of::<ID3D12Device_Vtbl>() / size_of::<usize>();
    let unforeseen: unsafe extern "system" fn() = unforeseen;
    // SAFETY: a table holds pointers of functions alone, or numbers as large in the place of those
    // that the binding was not asked for. Those left as they are here stop the program, whatever they
    // are given.
    let mut table = unsafe {
        std::mem::transmute::<[unsafe extern "system" fn(); FUNCTIONS], ID3D12Device_Vtbl>(
            [unforeseen; FUNCTIONS],
        )
    };
    table.base__.base__ = IUnknown_Vtbl {
        QueryInterface: no_other_interface,
        AddRef,
        Release,
    };
    table.GetDeviceRemovedReason = GetDeviceRemovedReason;
    table.GetDescriptorHandleIncrementSize = GetDescriptorHandleIncrementSize;
    table.CreateShaderResourceView = CreateShaderResourceView;
    table.CreateRenderTargetView = CreateRenderTargetView;
    table.CopyDescriptorsSimple = CopyDescriptorsSimple;
    table.CreateCommittedResource = CreateCommittedResource;
    table.CreateDescriptorHeap = CreateDescriptorHeap;
    table.CreateRootSignature = CreateRootSignature;
    table.CreateGraphicsPipelineState = CreateGraphicsPipelineState;
    table.CreateQueryHeap = CreateQueryHeap;
    table
}

/// A function of Direct3D's that the renderer is not known to call.
unsafe extern "system" fn unforeseen() {
    eprintln!("a renderer calls a function of the device that `refusals_d3d12.rs` does not hold");
    std::process::abort();
}

/// # Safety
///
/// As COM's.
unsafe extern "system" fn no_other_interface(
    _: *mut c_void,
    _: *const GUID,
    interface: *mut *mut c_void,
) -> HRESULT {
    // SAFETY: the caller's word: the result is written there.
    unsafe { interface.write(std::ptr::null_mut()) };
    E_NOINTERFACE
}

/// # Safety
///
/// As COM's.
unsafe extern "system" fn AddRef(this: *mut c_void) -> u32 {
    // SAFETY: the caller's word: the object is live.
    let device = unsafe { &*this.cast::<StandIn>() };
    device.references.fetch_add(1, Ordering::SeqCst) + 1
}

/// # Safety
///
/// As COM's.
unsafe extern "system" fn Release(this: *mut c_void) -> u32 {
    let this = this.cast::<StandIn>();
    // SAFETY: the caller's word: the object is live, and gives a reference back; with the last one,
    // nothing else reaches it, and its box, which `stand_in` gave up, is dropped once.
    unsafe {
        let left = (*this).references.fetch_sub(1, Ordering::SeqCst) - 1;
        if left == 0 {
            drop(Box::from_raw(this));
        }
        left
    }
}

/// # Safety
///
/// As Direct3D's.
unsafe extern "system" fn GetDeviceRemovedReason(this: *mut c_void) -> HRESULT {
    if let Some(result) = refused("GetDeviceRemovedReason") {
        return result;
    }
    // SAFETY: the caller's word, which is the same.
    match unsafe { own(this).GetDeviceRemovedReason() } {
        Ok(()) => S_OK,
        Err(error) => error.code(),
    }
}

/// # Safety
///
/// As Direct3D's.
unsafe extern "system" fn GetDescriptorHandleIncrementSize(
    this: *mut c_void,
    kind: D3D12_DESCRIPTOR_HEAP_TYPE,
) -> u32 {
    // SAFETY: the caller's word, which is the same.
    unsafe { own(this).GetDescriptorHandleIncrementSize(kind) }
}

/// Writes functions that hand a call to the driver's device through its own table, their names and
/// their arguments the same: the calls that answer nothing.
macro_rules! handed {
    ($($name:ident($($argument:ident: $type:ty),*);)*) => {
        $(
            /// # Safety
            ///
            /// As Direct3D's.
            unsafe extern "system" fn $name(this: *mut c_void, $($argument: $type),*) {
                // SAFETY: the caller's word, which is the same; the function is that device's.
                unsafe {
                    let own = own(this);
                    (Interface::vtable(own).$name)(own.as_raw(), $($argument),*)
                }
            }
        )*
    };
}

handed! {
    CreateShaderResourceView(
        resource: *mut c_void,
        description: *const D3D12_SHADER_RESOURCE_VIEW_DESC,
        place: D3D12_CPU_DESCRIPTOR_HANDLE
    );
    CreateRenderTargetView(
        resource: *mut c_void,
        description: *const D3D12_RENDER_TARGET_VIEW_DESC,
        place: D3D12_CPU_DESCRIPTOR_HANDLE
    );
    CopyDescriptorsSimple(
        count: u32,
        to: D3D12_CPU_DESCRIPTOR_HANDLE,
        from: D3D12_CPU_DESCRIPTOR_HANDLE,
        kind: D3D12_DESCRIPTOR_HEAP_TYPE
    );
}

/// Writes functions that make an object, counted, and refused where a test asks it.
macro_rules! makers {
    ($($name:ident($($argument:ident: $type:ty),*);)*) => {
        $(
            /// # Safety
            ///
            /// As Direct3D's.
            unsafe extern "system" fn $name(
                this: *mut c_void,
                $($argument: $type,)*
                kind: *const GUID,
                object: *mut *mut c_void,
            ) -> HRESULT {
                if let Some(result) = refused(stringify!($name)) {
                    return result;
                }
                // SAFETY: the caller's word, which is the same; the function is that device's, and
                // what it made, if it did, is live.
                unsafe {
                    let own = own(this);
                    let table = Interface::vtable(own);
                    let made = (table.$name)(own.as_raw(), $($argument,)* kind, object);
                    if made.is_ok() {
                        count(object.read());
                    }
                    made
                }
            }
        )*
    };
}

makers! {
    CreateCommittedResource(
        memory: *const D3D12_HEAP_PROPERTIES,
        flags: D3D12_HEAP_FLAGS,
        description: *const D3D12_RESOURCE_DESC,
        state: D3D12_RESOURCE_STATES,
        clear: *const D3D12_CLEAR_VALUE
    );
    CreateDescriptorHeap(description: *const D3D12_DESCRIPTOR_HEAP_DESC);
    CreateRootSignature(node: u32, bytes: *const c_void, length: usize);
    CreateGraphicsPipelineState(description: *const D3D12_GRAPHICS_PIPELINE_STATE_DESC);
    CreateQueryHeap(description: *const D3D12_QUERY_HEAP_DESC);
}

/// What an object of Direct3D's holds until it is destroyed, and is counted by.
#[repr(C)]
struct Token {
    table: &'static IUnknown_Vtbl,
    references: AtomicU32,
}

static TOKEN: IUnknown_Vtbl = IUnknown_Vtbl {
    QueryInterface: no_other_interface,
    AddRef: add_token,
    Release: release_token,
};

/// Counts `object`, just made, until it is destroyed.
///
/// # Safety
///
/// `object` is a live object of Direct3D's.
unsafe fn count(object: *mut c_void) {
    LIVE.fetch_add(1, Ordering::SeqCst);
    let token = Box::new(Token {
        table: &TOKEN,
        references: AtomicU32::new(1),
    });
    // SAFETY: the object is live by the caller's word, and every one that a device makes holds data
    // of its user's; the token's pointer is that of an object whose first field points to its table,
    // and its one reference goes to the interface, whose drop leaves the object's.
    unsafe {
        let token = IUnknown::from_raw(Box::into_raw(token).cast());
        ID3D12Object::from_raw_borrowed(&object)
            .expect("an object is made")
            .SetPrivateDataInterface(
                &GUID::from_u128(0x0b1a_6a5e_90c7_4d1b_8f0e_6f2d_31c4_a977),
                &token,
            )
            .expect("the object holds its token");
    }
}

/// # Safety
///
/// As COM's.
unsafe extern "system" fn add_token(this: *mut c_void) -> u32 {
    // SAFETY: the caller's word: the token is live.
    let token = unsafe { &*this.cast::<Token>() };
    token.references.fetch_add(1, Ordering::SeqCst) + 1
}

/// # Safety
///
/// As COM's.
unsafe extern "system" fn release_token(this: *mut c_void) -> u32 {
    let this = this.cast::<Token>();
    // SAFETY: the caller's word: the token is live, and gives a reference back; with the last one,
    // nothing else reaches it, and its box, which `count` gave up, is dropped once.
    unsafe {
        let left = (*this).references.fetch_sub(1, Ordering::SeqCst) - 1;
        if left == 0 {
            drop(Box::from_raw(this));
            LIVE.fetch_sub(1, Ordering::SeqCst);
        }
        left
    }
}
