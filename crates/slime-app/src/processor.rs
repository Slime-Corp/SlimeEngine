//! The message of a program on a processor older than those it is built for
//! (`docs/rules/engine/tiers.md`).
//!
//! The whole program may hold instructions that such a processor lacks, `main` among it, on the
//! first of which the system ends the program without a word that a player would understand. The
//! check runs before `main`, and uses nothing that such a processor lacks. A build for any
//! `x86-64` processor, by a `target-cpu` of one's own, holds no check.

use std::arch::x86_64::{__cpuid, __cpuid_count};
use std::io::Write as _;

/// The bits of `ecx` that the processor's leaf 1 gives: FMA, MOVBE, the system's saving of the wide
/// registers, AVX and F16C.
const LEAF_1_ECX: u32 = 1 << 12 | 1 << 22 | 1 << 27 | 1 << 28 | 1 << 29;
/// The bits of `ebx` of leaf 7: BMI1, AVX2 and BMI2.
const LEAF_7_EBX: u32 = 1 << 3 | 1 << 5 | 1 << 8;
/// The bit of `ecx` of the extended leaf 1: LZCNT.
const EXTENDED_1_ECX: u32 = 1 << 5;

const MESSAGE: &[u8] = b"This program needs a processor with AVX2 and FMA, as Intel's Core has \
    since 2013 and every AMD Ryzen. This computer's has not, and cannot run it.\n";

/// Whether the processor has what the level `x86-64-v3` adds to the one before, which every
/// processor with AVX2 has.
///
/// It asks the processor itself: `is_x86_feature_detected!` answers yes without asking for what the
/// program is built with.
fn is_recent_enough() -> bool {
    let has = |register: u32, bits: u32| register & bits == bits;
    __cpuid(0).eax >= 7
        && has(__cpuid(1).ecx, LEAF_1_ECX)
        && has(__cpuid_count(7, 0).ebx, LEAF_7_EBX)
        && has(__cpuid(0x8000_0001).ecx, EXTENDED_1_ECX)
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
// SAFETY: the system's loader on Linux, and the C runtime on Windows, call each function of this
// section once, on the program's first thread, after the C library's own start. `check` takes no
// argument, returns nothing and cannot unwind; it uses of the standard library only standard error
// and the exit, which need nothing that Rust sets up before `main`.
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
