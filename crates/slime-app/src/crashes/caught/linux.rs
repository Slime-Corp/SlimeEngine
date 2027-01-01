//! The signals by which Linux tells a program of its crash.
//!
//! The handler does what `signal-safety(7)` allows alone: it reads what the kernel gives it, writes
//! with `write`, reads `/proc/self/maps` with `read`, both opened before, and lets the signal go to
//! what handled it before, Rust's own handler of a stack that overflows, or the kernel, which ends
//! the program and keeps its memory where the system is set to.

use std::collections::HashMap;
use std::ffi::{c_int, c_void};
use std::fs::File;
use std::io::{self, Read as _, Write as _};
use std::os::fd::AsRawFd as _;
use std::path::Path;
use std::sync::OnceLock;

use super::{Caught, MOST_PLACES, line, tell};

/// The signals of a crash, their names and what they say.
const SIGNALS: [(c_int, &str); 6] = [
    (
        libc::SIGSEGV,
        "SIGSEGV, memory that the program may not touch",
    ),
    (
        libc::SIGBUS,
        "SIGBUS, memory that is not there any more, as of a file cut short",
    ),
    (
        libc::SIGILL,
        "SIGILL, an instruction that the processor refuses, as a program that stops itself runs",
    ),
    (
        libc::SIGFPE,
        "SIGFPE, an operation without a result, as an integer divided by zero",
    ),
    (
        libc::SIGABRT,
        "SIGABRT, a part of the program stopped it, as a library does at a fault that it finds",
    ),
    (
        libc::SIGTRAP,
        "SIGTRAP, a part of the program stopped it at a trap",
    ),
];

/// What handled each of [`SIGNALS`] before.
static BEFORE: OnceLock<[libc::sigaction; SIGNALS.len()]> = OnceLock::new();

/// The name of the file of the stack in the run's folder: its bytes, from where the crash came.
const STACK: &str = "stack";

/// How much of the stack is kept, in bytes: where the last dozens of calls lie.
const STACK_BYTES: usize = 16 << 10;

pub(super) struct More {
    stack: File,
    /// What the program maps, as the kernel tells it when it is read.
    maps: File,
}

impl More {
    pub(super) fn open(folder: &Path) -> io::Result<Self> {
        Ok(Self {
            stack: File::create_new(folder.join(STACK))?,
            maps: File::open("/proc/self/maps")?,
        })
    }
}

/// Has [`catch`] called at each of [`SIGNALS`], once for the process.
pub(super) fn install() -> io::Result<()> {
    if BEFORE.get().is_some() {
        return Ok(());
    }
    // Known before the first handler is there, which reads them.
    let mut before = [unhandled(); SIGNALS.len()];
    for (before, (signal, _)) in before.iter_mut().zip(SIGNALS) {
        set(signal, None, Some(before))?;
    }
    if BEFORE.set(before).is_err() {
        return Ok(());
    }
    let mut ours = unhandled();
    ours.sa_sigaction = catch as *const () as usize;
    // On the stack that Rust gives each of its threads for this, as the thread's may be full.
    ours.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
    for (signal, _) in SIGNALS {
        set(signal, Some(&ours), None)?;
    }
    Ok(())
}

/// A signal left to the kernel.
fn unhandled() -> libc::sigaction {
    #[expect(unsafe_code, reason = "a structure of C's")]
    // SAFETY: integers, a set of bits and an optional function: each may be zero, which is
    // `SIG_DFL`, no flag and no signal blocked.
    unsafe {
        std::mem::zeroed()
    }
}

/// Sets what handles `signal`, where `new` gives it, and tells in `old` what did.
fn set(
    signal: c_int,
    new: Option<&libc::sigaction>,
    old: Option<&mut libc::sigaction>,
) -> io::Result<()> {
    let new = new.map_or(std::ptr::null(), std::ptr::from_ref);
    let old = old.map_or(std::ptr::null_mut(), std::ptr::from_mut);
    #[expect(unsafe_code, reason = "a call to the system")]
    // SAFETY: each pointer is null or to a structure that lives through the call. A handler is
    // `catch`, of the type that `SA_SIGINFO` asks and which does what a handler may, or one that
    // this same call gave.
    let done = unsafe { libc::sigaction(signal, new, old) };
    if done == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// What the kernel calls at a crash.
extern "C" fn catch(signal: c_int, info: *mut libc::siginfo_t, context: *mut c_void) {
    #[expect(unsafe_code, reason = "what the kernel gives a handler of signals")]
    // SAFETY: with `SA_SIGINFO`, the kernel gives both pointers, valid until the handler returns,
    // the second to a `ucontext_t`.
    let (info, context) = unsafe { (&*info, &*context.cast::<libc::ucontext_t>()) };
    tell(|ready| {
        line(
            &ready.crash,
            format_args!(
                "signal {signal} {} {:x}",
                u8::from(sent_by_another(info)),
                address(signal, info)
            ),
        )?;
        let (place, stack) = registers(context);
        line(&ready.crash, format_args!("place {place:x}"))?;
        thread(&ready.crash)?;
        keep_stack(&ready.more.stack, stack);
        line(&ready.crash, format_args!("maps"))?;
        let mut bytes = [0; 512];
        loop {
            match ready.more.maps.read(&mut bytes)? {
                0 => return Ok(()),
                read => ready.crash.write_all(&bytes[..read])?,
            }
        }
    });
    // A signal that was sent does not come again by itself, and what handled it before may count on
    // that: Rust's own handler lets the first one go by. The kernel ends the program.
    let sent = info.si_code <= 0;
    let before = SIGNALS
        .iter()
        .position(|(caught, _)| *caught == signal && !sent)
        .and_then(|at| BEFORE.get()?.get(at));
    let _ = set(signal, Some(before.unwrap_or(&unhandled())), None);
    // What faulted faults again once this returns, but for a trap, which is passed.
    if sent || signal == libc::SIGTRAP {
        #[expect(unsafe_code, reason = "a call to the system")]
        // SAFETY: it takes a number, and may be called by a handler.
        unsafe {
            libc::raise(signal);
        }
    }
}

/// Whether another process sent the signal of `info`, rather than the kernel or the program itself.
fn sent_by_another(info: &libc::siginfo_t) -> bool {
    if info.si_code > 0 {
        return false;
    }
    #[expect(
        unsafe_code,
        reason = "a field of a union of C's, and a call to the system"
    )]
    // SAFETY: a signal that a process sent, whose code is zero or below, carries its number, 0 for
    // one of another container; the other takes nothing and never fails.
    let (sender, own) = unsafe { (info.si_pid(), libc::getpid()) };
    sender != own
}

/// The address at which the kernel says that `signal` came, 0 where it says none.
fn address(signal: c_int, info: &libc::siginfo_t) -> usize {
    if info.si_code <= 0 || signal == libc::SIGABRT {
        return 0;
    }
    #[expect(unsafe_code, reason = "a field of a union of C's")]
    // SAFETY: the kernel gives the address with each other signal of `SIGNALS` that it makes.
    let address = unsafe { info.si_addr() };
    address as usize
}

/// The address of the instruction at which the crash came, and that of the top of the stack.
#[cfg(target_arch = "x86_64")]
fn registers(context: &libc::ucontext_t) -> (usize, usize) {
    let register = |register: c_int| {
        let register = usize::try_from(register).unwrap_or(0);
        context.uc_mcontext.gregs[register].cast_unsigned() as usize
    };
    (register(libc::REG_RIP), register(libc::REG_RSP))
}

/// No processor but those of `x86_64` is supported yet: neither is known.
#[cfg(not(target_arch = "x86_64"))]
fn registers(_: &libc::ucontext_t) -> (usize, usize) {
    (0, 0)
}

/// Writes the name of the thread that crashed.
fn thread(crash: &File) -> io::Result<()> {
    let mut name = [0_u8; 16];
    #[expect(unsafe_code, reason = "a call to the system")]
    // SAFETY: the call writes 16 bytes at most, its last a zero, where `name` has room for them.
    unsafe {
        libc::prctl(libc::PR_GET_NAME, name.as_mut_ptr());
    }
    let length = name.iter().position(|byte| *byte == 0).unwrap_or(0);
    let name = std::str::from_utf8(&name[..length]).unwrap_or("");
    line(crash, format_args!("thread {name}"))
}

/// Writes [`STACK_BYTES`] of the stack from `top` on, but for what may not be read: past where the
/// stack begins, and the guard below it, in which `top` is once the stack overflowed.
fn keep_stack(stack: &File, top: usize) {
    // `top` may be anything in a program that crashed, the end of the addresses included.
    /// No part crosses a page: the kernel may refuse the whole of one that it cannot read to its end.
    const PART: usize = 1 << 10;
    let mut from = top;
    while from - top < STACK_BYTES {
        let length = PART - from % PART;
        #[expect(unsafe_code, reason = "a call to the system")]
        // SAFETY: nothing here reads the address: the kernel does, which refuses the call where it
        // may not be read, whatever it is.
        unsafe {
            libc::write(
                stack.as_raw_fd(),
                std::ptr::with_exposed_provenance(from),
                length,
            );
        }
        let Some(next) = from.checked_add(length) else {
            return;
        };
        from = next;
    }
}

/// What `text`, the file of the crash, and the stack beside it in `folder` tell.
pub(super) fn read(text: &str, folder: &Path) -> Caught {
    let mut caught = Caught::default();
    let (head, maps) = text.split_once("\nmaps\n").unwrap_or((text, ""));
    let modules = modules(maps);
    for fact in head.lines() {
        let (name, value) = fact.split_once(' ').unwrap_or((fact, ""));
        match name {
            "after" => caught.after = value.parse().unwrap_or(0),
            "signal" => caught.cause = cause(value),
            "thread" => value.clone_into(&mut caught.thread),
            "place" => {
                let address = u64::from_str_radix(value, 16);
                caught.place = address.ok().and_then(|address| place(&modules, address));
            }
            _ => {}
        }
    }
    let stack = slime_files::read(&folder.join(STACK), 2 * STACK_BYTES as u64).unwrap_or_default();
    let (words, _) = stack.as_chunks::<8>();
    let places = words
        .iter()
        .filter_map(|word| place(&modules, u64::from_ne_bytes(*word)));
    caught.stack = places.take(MOST_PLACES).collect();
    caught
}

/// The signal, whether another process sent it, and its address of `value`, in words.
fn cause(value: &str) -> String {
    let mut words = value.split(' ');
    let signal: Option<c_int> = words.next().and_then(|word| word.parse().ok());
    let named = SIGNALS.iter().find(|(known, _)| Some(*known) == signal);
    let mut cause = named.map_or_else(
        || format!("the signal {value}"),
        |(_, name)| (*name).to_owned(),
    );
    if words.next().is_some_and(|by_another| by_another == "1") {
        cause.push_str("; another program sent the signal");
    }
    if let Some(address) = words.next().filter(|address| *address != "0") {
        cause.push_str(", at the address 0x");
        cause.push_str(address);
    }
    cause
}

/// Code that the program maps from a file: its addresses, where the file's first byte is, and the
/// file's name.
struct Module<'t> {
    from: u64,
    to: u64,
    base: u64,
    name: &'t str,
}

/// The code of `maps`, as `/proc/self/maps` tells it.
fn modules(maps: &str) -> Vec<Module<'_>> {
    let mut bases = HashMap::new();
    let mut modules = Vec::new();
    for map in maps.lines() {
        // `<from>-<to> <permissions> <offset> <device> <inode>   <path>`
        let mut words = map.splitn(6, ' ');
        let mut word = || words.next().unwrap_or("");
        let (range, permissions, offset, _, _, path) =
            (word(), word(), word(), word(), word(), word().trim());
        let Some((from, to)) = range.split_once('-') else {
            continue;
        };
        let (Ok(from), Ok(to)) = (u64::from_str_radix(from, 16), u64::from_str_radix(to, 16))
        else {
            continue;
        };
        if !path.starts_with('/') && !path.starts_with('[') {
            continue;
        }
        if offset.bytes().all(|digit| digit == b'0') {
            bases.entry(path).or_insert(from);
        }
        if permissions.contains('x') {
            modules.push(Module {
                from,
                to,
                base: bases.get(path).copied().unwrap_or(from),
                name: path.rsplit('/').next().unwrap_or(path),
            });
        }
    }
    modules
}

/// `address` as the place of a module, if it is in the code of one.
fn place(modules: &[Module<'_>], address: u64) -> Option<String> {
    let module = modules
        .iter()
        .find(|module| (module.from..module.to).contains(&address))?;
    // A file mapped again elsewhere may lie below where it was first.
    let offset = address.wrapping_sub(module.base);
    Some(format!("{}+{offset:#x}", module.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAPS: &str = "\
55d0c0000000-55d0c0100000 r--p 00000000 00:1f 77                         /home/ann/my game/editor
55d0c0100000-55d0c0200000 r-xp 00100000 00:1f 77                         /home/ann/my game/editor
55d0c1000000-55d0c1100000 rw-p 00000000 00:00 0                          [heap]
7f0000000000-7f0000001000 r-xp 00000000 00:00 0
7f00a0000000-7f00a0001000 r-xp 00000000 00:1f 78                         /lib/libdriver.so (deleted)
";

    #[test]
    fn an_address_is_told_by_its_module_and_never_by_a_path() {
        let modules = modules(MAPS);
        let place = |address| place(&modules, address);
        assert_eq!(place(0x55d0_c010_0042).as_deref(), Some("editor+0x100042"));
        assert_eq!(
            place(0x7f00_a000_0010).as_deref(),
            Some("libdriver.so (deleted)+0x10")
        );
        // Not code, memory of no file, and nothing.
        for address in [
            0x55d0_c000_0000,
            0x55d0_c100_0000,
            0x7f00_0000_0000,
            0,
            u64::MAX,
        ] {
            assert_eq!(place(address), None, "{address:x}");
        }
    }

    #[test]
    fn a_stack_at_the_end_of_the_addresses_ends() {
        let path = std::env::temp_dir().join(format!("slime-app-stack-{}", std::process::id()));
        let file = File::create(&path).expect("created");
        for top in [usize::MAX, usize::MAX - 255, usize::MAX - STACK_BYTES, 0, 8] {
            keep_stack(&file, top);
        }
        // No program reads there.
        let length = file.metadata().expect("its size").len();
        std::fs::remove_file(&path).expect("removed");
        assert_eq!(length, 0);
    }

    #[test]
    fn what_a_crash_left_half_written_still_reads() {
        let whole =
            format!("after 12\nsignal 11 0 8\nplace 55d0c0100042\nthread main\nmaps\n{MAPS}");
        let nowhere = Path::new("/nonexistent");
        let caught = read(&whole, nowhere);
        assert_eq!((caught.after, caught.thread.as_str()), (12, "main"));
        assert_eq!(caught.place.as_deref(), Some("editor+0x100042"));
        assert!(
            caught.cause.ends_with("at the address 0x8"),
            "{}",
            caught.cause
        );
        for cut in 0..whole.len() {
            let _ = read(&whole[..cut], nowhere).text();
        }
        assert!(cause("11 1 0").ends_with("another program sent the signal"));
        assert_eq!(cause("99 x"), "the signal 99 x");
    }
}
