//! The exceptions that nothing in the program handles, of which Windows tells a filter.
//!
//! The filter asks the system itself what lies at an address, never the loader, whose lock the
//! thread that crashed may hold; and lets the exception go to the filter before it, then to
//! Windows, which ends the program and keeps its own report.

use std::ffi::c_void;
use std::fs::File;
use std::io;
use std::path::Path;
use std::sync::OnceLock;

use windows_sys::Win32::System::Diagnostics::Debug::{
    EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS, LPTOP_LEVEL_EXCEPTION_FILTER, ReadProcessMemory,
    SetUnhandledExceptionFilter,
};
use windows_sys::Win32::System::Memory::{MEM_IMAGE, MEMORY_BASIC_INFORMATION, VirtualQuery};
use windows_sys::Win32::System::ProcessStatus::K32GetMappedFileNameW;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThreadId};

use super::{Caught, MOST_PLACES, line, tell};

/// The exceptions that a program meets, their codes, their names and what they say.
const EXCEPTIONS: [(u32, &str); 6] = [
    (
        ACCESS,
        "an access violation, memory that the program may not touch",
    ),
    (
        0xC000_0006,
        "an error of a page, memory that is not there any more, as of a file cut short",
    ),
    (
        0xC000_001D,
        "an illegal instruction, as a program that stops itself runs",
    ),
    (0xC000_0094, "an integer divided by zero"),
    (0xC000_00FD, "a stack that overflowed"),
    (
        0x8000_0003,
        "a breakpoint, by which a part of the program stopped it",
    ),
];

/// `STATUS_ACCESS_VIOLATION`.
const ACCESS: u32 = 0xC000_0005;

/// How many addresses of the stack are looked at: where the last dozens of calls lie.
const STACK_WORDS: usize = 2048;

/// What handled the exceptions before.
static BEFORE: OnceLock<LPTOP_LEVEL_EXCEPTION_FILTER> = OnceLock::new();

/// Has [`filter`] called at each exception that nothing handles, once for the process.
#[expect(clippy::unnecessary_wraps, reason = "as Linux's, which may fail")]
pub(super) fn install() -> io::Result<()> {
    BEFORE.get_or_init(|| {
        #[expect(unsafe_code, reason = "a call to Windows' API")]
        // SAFETY: the filter is a function of the type asked, there as long as the program, which
        // does what one may.
        unsafe {
            SetUnhandledExceptionFilter(Some(filter))
        }
    });
    Ok(())
}

/// What Windows calls at a crash.
#[expect(unsafe_code, reason = "what Windows gives a filter of exceptions")]
unsafe extern "system" fn filter(exception: *const EXCEPTION_POINTERS) -> i32 {
    // SAFETY: Windows gives pointers to structures that live through the call.
    let (record, context) = unsafe {
        let exception = &*exception;
        (&*exception.ExceptionRecord, &*exception.ContextRecord)
    };
    tell(|ready| {
        let code = record.ExceptionCode.cast_unsigned();
        // The second of an access violation's facts is the address that the program touched.
        let address = match record.NumberParameters {
            2.. if code == ACCESS => record.ExceptionInformation[1],
            _ => 0,
        };
        line(&ready.crash, format_args!("exception {code:x} {address:x}"))?;
        #[expect(unsafe_code, reason = "a call to Windows' API")]
        // SAFETY: it takes nothing and never fails.
        let thread = unsafe { GetCurrentThreadId() };
        line(&ready.crash, format_args!("thread number {thread}"))?;
        place(&ready.crash, "place", record.ExceptionAddress as usize)?;
        stack(&ready.crash, top_of(context))
    });
    match BEFORE.get() {
        // SAFETY: another filter, called as Windows would, with what it gave.
        Some(Some(before)) => unsafe { before(exception) },
        _ => EXCEPTION_CONTINUE_SEARCH,
    }
}

/// The address of the top of the stack.
#[cfg(target_arch = "x86_64")]
fn top_of(context: &windows_sys::Win32::System::Diagnostics::Debug::CONTEXT) -> usize {
    usize::try_from(context.Rsp).unwrap_or(0)
}

/// No processor but those of `x86_64` is supported yet: it is not known.
#[cfg(not(target_arch = "x86_64"))]
fn top_of(_: &windows_sys::Win32::System::Diagnostics::Debug::CONTEXT) -> usize {
    0
}

/// Writes the places that the stack holds, from `top` on.
fn stack(crash: &File, top: usize) -> io::Result<()> {
    let mut words = [0_usize; 64];
    let mut written = 0;
    for part in 0..STACK_WORDS / words.len() {
        let from = top.wrapping_add(part * size_of_val(&words));
        #[expect(unsafe_code, reason = "calls to Windows' API")]
        // SAFETY: it writes as many bytes as `words` has, and it alone reads the address, refused
        // where it may not be read, whatever it is.
        let read = unsafe {
            ReadProcessMemory(
                GetCurrentProcess(),
                std::ptr::with_exposed_provenance(from),
                words.as_mut_ptr().cast(),
                size_of_val(&words),
                std::ptr::null_mut(),
            )
        };
        if read == 0 {
            return Ok(());
        }
        for word in words {
            if written == MOST_PLACES {
                return Ok(());
            }
            written += usize::from(place(crash, "stack", word)?);
        }
    }
    Ok(())
}

/// Writes `address`, called `name`, as the place of a module, and whether it is in the code of one.
fn place(crash: &File, name: &str, address: usize) -> io::Result<bool> {
    /// What lets a page be run, among the protections of memory.
    const RUN: u32 = 0xF0;
    let address: *const c_void = std::ptr::with_exposed_provenance(address);
    let mut memory = MEMORY_BASIC_INFORMATION::default();
    let mut path = [0_u16; 512];
    #[expect(unsafe_code, reason = "calls to Windows' API")]
    // SAFETY: each writes as much as the structure or the array given holds, whatever the address,
    // which it only looks up.
    let length = unsafe {
        let found = VirtualQuery(address, &raw mut memory, size_of_val(&memory));
        if found == 0 || memory.Type != MEM_IMAGE || memory.Protect & RUN == 0 {
            return Ok(false);
        }
        let most = u32::try_from(path.len()).unwrap_or(0);
        K32GetMappedFileNameW(GetCurrentProcess(), address, path.as_mut_ptr(), most)
    };
    let path = &path[..path.len().min(length as usize)];
    // The name alone: a path may name the person.
    let module = path.rsplit(|unit| *unit == u16::from(b'\\')).next();
    let offset = (address as usize).wrapping_sub(memory.AllocationBase as usize);
    line(
        crash,
        format_args!("{name} {}+{offset:#x}", Utf16(module.unwrap_or_default())),
    )?;
    Ok(true)
}

/// A text of Windows' written without allocating.
struct Utf16<'t>(&'t [u16]);

impl std::fmt::Display for Utf16<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write as _;
        char::decode_utf16(self.0.iter().copied())
            .try_for_each(|unit| f.write_char(unit.unwrap_or(char::REPLACEMENT_CHARACTER)))
    }
}

/// What `text`, the file of the crash, tells.
pub(super) fn read(text: &str, _: &Path) -> Caught {
    let mut caught = Caught::default();
    for fact in text.lines() {
        let (name, value) = fact.split_once(' ').unwrap_or((fact, ""));
        match name {
            "after" => caught.after = value.parse().unwrap_or(0),
            "exception" => caught.cause = cause(value),
            "thread" => value.clone_into(&mut caught.thread),
            "place" => caught.place = Some(value.to_owned()),
            "stack" => caught.stack.push(value.to_owned()),
            _ => {}
        }
    }
    caught
}

/// The exception and its address of `value`, in words.
fn cause(value: &str) -> String {
    let (code, address) = value.split_once(' ').unwrap_or((value, "0"));
    let known = u32::from_str_radix(code, 16).ok().and_then(|code| {
        EXCEPTIONS
            .iter()
            .find_map(|(known, name)| (*known == code).then_some(*name))
    });
    let mut cause = known.map_or_else(
        || format!("the exception 0x{code}"),
        |name| format!("{name} (0x{code})"),
    );
    if address != "0" {
        cause.push_str(", at the address 0x");
        cause.push_str(address);
    }
    cause
}
