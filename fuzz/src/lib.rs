//! What every target of `targets/` shares. A target names what the tests of its crate hold in
//! `tests/common/fuzzed.rs`: the valid files that a reader starts from, and the function that tries it.

use std::path::Path;

pub use libfuzzer_sys;

/// The directory where a target writes the valid files that it starts from, before libFuzzer reads
/// them there: `scripts/fuzz.sh` sets it.
const VALID: &str = "SLIME_FUZZ_VALID";

/// Writes `files` where [`VALID`] says, if it is set.
pub fn write(files: &[Vec<u8>]) {
    let Some(directory) = std::env::var_os(VALID) else {
        return;
    };
    for (index, file) in files.iter().enumerate() {
        std::fs::write(Path::new(&directory).join(index.to_string()), file)
            .expect("the directory that the script made takes the valid files");
    }
}

/// The target that gives the function `$read` the files `$files`, and what the fuzzer makes of them.
#[macro_export]
macro_rules! target {
    ($files:path, $read:path) => {
        $crate::libfuzzer_sys::fuzz_target!(
            init: $crate::write(&$files()),
            |bytes: &[u8]| {
                $read(bytes);
            }
        );
    };
}
