//! Code shared by the test programs of this directory, which each include it with `mod common;`.

use std::path::PathBuf;

#[cfg(feature = "agents")]
pub mod agents;
#[cfg(target_os = "linux")]
pub mod input_method;

/// The example named `name`, built in this test's profile. Cargo puts it in `<profile>/examples/`,
/// as its book documents, and, with its default build directory, this test below the same
/// `<profile>` directory, in a layout that Cargo keeps internal: the example is in the test's
/// nearest ancestor that holds one. A build directory moved elsewhere (`build.build-dir`) finds
/// none (`docs/debt.md`).
pub fn example(name: &str) -> PathBuf {
    let test = std::env::current_exe().expect("the test's path");
    let name = format!("examples/{name}{}", std::env::consts::EXE_SUFFIX);
    test.ancestors()
        .map(|directory| directory.join(&name))
        .find(|example| example.is_file())
        .unwrap_or_else(|| {
            panic!(
                "no {name} above {}: cargo build -p uwui-desktop --features agents --example \
                 application --example blank",
                test.display()
            )
        })
}

/// How many events named `name` the trace `trace` holds, complete or instant: `frame`, `input to
/// present`, `shown`.
pub fn traced(trace: &str, name: &str) -> usize {
    let event = format!("{{\"name\":\"{name}\",");
    trace
        .lines()
        .filter(|line| {
            line.starts_with(&event)
                && (line.contains("\"ph\":\"X\"") || line.contains("\"ph\":\"i\""))
        })
        .count()
}

/// Where the *Add* button's middle lies in the window, in logical pixels: the bar's padding, then
/// half the button, `examples/application.rs`.
pub const ADD: [f64; 2] = [12.0 + 44.0, 8.0 + 14.0];
