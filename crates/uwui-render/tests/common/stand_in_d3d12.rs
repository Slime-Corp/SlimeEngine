//! What stands in for an object of Direct3D's, between a renderer and the driver: a table of
//! functions of its own before the driver's object, to which each hands what it is given. Only the
//! calls that the renderer makes are there: another one stops the program.

#![expect(
    unsafe_code,
    non_snake_case,
    reason = "the functions are COM's, by its names, called through its tables"
)]

use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicU32, Ordering};

use windows::Win32::Foundation::E_NOINTERFACE;
use windows::core::{GUID, HRESULT, IUnknown_Vtbl, Interface};

/// An object that stands in for `own`, as an interface's pointer finds it: its table first.
#[repr(C)]
struct StandIn<I: Interface> {
    table: Box<I::Vtable>,
    references: AtomicU32,
    own: I,
}

/// The object that stands in for `own`, whose functions are those of `table`, and whose references
/// are its own.
///
/// # Safety
///
/// `table` is that of the interface `I`, each function of which takes a [`StandIn`] of that
/// interface, [`unforeseen_table`]'s among them.
pub unsafe fn stand_in<I: Interface>(own: &I, table: I::Vtable) -> I {
    let object = Box::new(StandIn {
        table: Box::new(table),
        references: AtomicU32::new(1),
        own: own.clone(),
    });
    // SAFETY: the pointer is that of an object whose first field points to a table of the interface's
    // functions, each of which takes such an object, by the caller's word; its one reference goes to
    // the interface.
    unsafe { I::from_raw(Box::into_raw(object).cast()) }
}

/// The driver's object behind `this`.
///
/// # Safety
///
/// `this` is a live [`StandIn`]'s of the interface `I`, for as long as the reference given is used.
pub unsafe fn own<'a, I: Interface>(this: *mut c_void) -> &'a I {
    // SAFETY: the caller's word.
    unsafe { &(*this.cast::<StandIn<I>>()).own }
}

/// A table whose functions each stop the program, whatever they are given.
///
/// # Safety
///
/// `T` is a table of COM's: pointers of functions alone, or numbers as large in the place of those
/// that the binding was not asked for.
pub unsafe fn unforeseen_table<T>() -> T {
    let mut table = MaybeUninit::<T>::uninit();
    let functions = table.as_mut_ptr().cast::<unsafe extern "system" fn()>();
    for index in 0..size_of::<T>() / size_of::<usize>() {
        // SAFETY: the place is one of the table's, which holds as many, of a pointer's size.
        unsafe { functions.add(index).write(unforeseen) };
    }
    // SAFETY: each of its functions was written.
    unsafe { table.assume_init() }
}

/// A function of Direct3D's that the renderer is not known to call.
unsafe extern "system" fn unforeseen() {
    eprintln!("a renderer calls a function of Direct3D's that its stand-in does not hold");
    std::process::abort();
}

/// What [`StandIn`] answers of its references, for the interface `I`.
pub const fn references<I: Interface>() -> IUnknown_Vtbl {
    IUnknown_Vtbl {
        QueryInterface: no_other_interface,
        AddRef: AddRef::<I>,
        Release: Release::<I>,
    }
}

/// # Safety
///
/// As COM's.
pub unsafe extern "system" fn no_other_interface(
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
/// As COM's, for a [`StandIn`] of the interface `I`.
unsafe extern "system" fn AddRef<I: Interface>(this: *mut c_void) -> u32 {
    // SAFETY: the caller's word: the object is live.
    let object = unsafe { &*this.cast::<StandIn<I>>() };
    object.references.fetch_add(1, Ordering::SeqCst) + 1
}

/// # Safety
///
/// As COM's, for a [`StandIn`] of the interface `I`.
unsafe extern "system" fn Release<I: Interface>(this: *mut c_void) -> u32 {
    let this = this.cast::<StandIn<I>>();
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

/// Writes functions that hand a call to the driver's own object, of the interface named, through its
/// table, their names and their arguments the same: calls that answer nothing.
macro_rules! handed {
    ($interface:ident: $($name:ident($($argument:ident: $type:ty),*);)*) => {
        $(
            /// # Safety
            ///
            /// As Direct3D's.
            unsafe extern "system" fn $name(this: *mut c_void, $($argument: $type),*) {
                // SAFETY: the caller's word, which is the same; the function is that object's.
                unsafe {
                    let own: &$interface = crate::stand_in::own(this);
                    (windows::core::Interface::vtable(own).$name)(
                        windows::core::Interface::as_raw(own),
                        $($argument),*
                    )
                }
            }
        )*
    };
}
pub(crate) use handed;
