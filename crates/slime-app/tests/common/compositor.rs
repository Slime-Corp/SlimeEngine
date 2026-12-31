//! What the tests that open windows ask of the headless Yuna that they run in, through `yuna msg`.

use std::process::{Child, Command};

/// A test's child, ended if the test panics before it waits for it.
pub struct KillOnDrop(pub Option<Child>);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Runs `yuna msg` with `arguments`, its socket found beside the environment's
/// `WAYLAND_DISPLAY`: what it printed, or why it failed.
pub fn yuna_msg(arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("yuna")
        .arg("msg")
        .args(arguments)
        .env_remove("YUNA_SOCKET")
        .output()
        .map_err(|error| format!("`yuna msg` does not run, Yuna not on the PATH? {error}"))?;
    let printed = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if output.status.success() {
        Ok(printed)
    } else {
        Err(format!(
            "`yuna msg {}` ended with {}: {printed} {}",
            arguments.join(" "),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Waits, for half a minute at most, for a window of the process `pid`: its number, or why none came.
pub fn window_of(pid: u32) -> Result<String, String> {
    yuna_msg(&["wait-window", "--pid", &pid.to_string(), "--timeout", "30"])
}
