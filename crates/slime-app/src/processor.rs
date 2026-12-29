//! The message of a program on a processor older than those it is built for
//! (`docs/rules/engine/tiers.md`).
//!
//! The whole program may hold instructions that such a processor lacks, `main` among it, on the
//! first of which the system ends the program without a word that a player would understand. The
//! check runs before `main`, and uses nothing that such a processor lacks: `docs/debt.md` says how
//! that is tried. A build for any `x86-64` processor, by a `target-cpu` of one's own, holds no
//! check.

use std::arch::x86_64::{__cpuid, __cpuid_count, _xgetbv};
use std::io::Write as _;

/// The bits of `ecx` that the processor's leaf 1 gives: FMA, MOVBE, OSXSAVE, with which the system
/// lets programs ask what it saves of the registers, AVX and F16C.
const LEAF_1_ECX: u32 = 1 << 12 | 1 << 22 | 1 << 27 | 1 << 28 | 1 << 29;
/// The bits of `ebx` of leaf 7: BMI1, AVX2 and BMI2.
const LEAF_7_EBX: u32 = 1 << 3 | 1 << 5 | 1 << 8;
/// The bit of `ecx` of the extended leaf 1: LZCNT.
const EXTENDED_1_ECX: u32 = 1 << 5;

/// The registers that the system saves when it goes from one program to another: SSE's, and the
/// upper half of AVX's. A system may turn the second off, on a processor that still announces AVX.
const SAVED_REGISTERS: u64 = 1 << 1 | 1 << 2;

const MESSAGE: &[u8] =
    b"This program needs a processor with AVX2 and FMA, as most of Intel's Core \
    have since 2013 and every AMD Ryzen. This computer's has not, or its system turns them off: \
    the program cannot run on it.\n";

/// Whether the processor has what the level `x86-64-v3` adds to the one before, which every
/// processor with AVX2 has, and the system lets programs use it.
///
/// It asks the processor itself: `is_x86_feature_detected!` answers yes without asking for what the
/// program is built with.
fn is_recent_enough() -> bool {
    let has = |register: u32, bits: u32| register & bits == bits;
    __cpuid(0).eax >= 7
        && has(__cpuid(1).ecx, LEAF_1_ECX)
        && has(__cpuid_count(7, 0).ebx, LEAF_7_EBX)
        && has(__cpuid(0x8000_0001).ecx, EXTENDED_1_ECX)
        && saved_registers() & SAVED_REGISTERS == SAVED_REGISTERS
}

/// The registers that the system saves, a bit for each kind. Only for a processor that announces
/// OSXSAVE.
#[expect(
    unsafe_code,
    reason = "what the system saves is asked by an instruction that not every processor has"
)]
fn saved_registers() -> u64 {
    // SAFETY: the only caller asks first for OSXSAVE, which says that the system lets programs use
    // this instruction; the register 0 exists wherever the instruction does.
    unsafe { _xgetbv(0) }
}

/// Ends the program, with [`MESSAGE`] on standard error, on a processor that cannot run it.
extern "C" fn check() {
    if !is_recent_enough() {
        // Nobody reads standard error where it cannot be written.
        let _ = std::io::stderr().write_all(MESSAGE);
        std::process::exit(1);
    }
}

#[expect(
    unsafe_code,
    reason = "only the system's list of functions to call before `main` runs one early enough"
)]
// SAFETY: in a program, the C library on Linux and the C runtime on Windows call each function of
// this section once, after their own start and before `main`; in a library loaded as a program
// runs, the thread that loads it does. `check` can be called so: it takes no argument, returns
// nothing, does not unwind, and is as safe to call from any thread as at any time. It uses of the
// standard library only standard error and the exit, which the library documents as working before
// `main` at its best effort.
#[cfg_attr(target_os = "linux", unsafe(link_section = ".init_array"))]
#[cfg_attr(windows, unsafe(link_section = ".CRT$XCU"))]
#[used]
static BEFORE_MAIN: extern "C" fn() = check;

#[cfg(test)]
mod tests {
    #[test]
    fn a_processor_that_runs_these_tests_is_recent_enough() {
        assert!(super::is_recent_enough());
    }
}
