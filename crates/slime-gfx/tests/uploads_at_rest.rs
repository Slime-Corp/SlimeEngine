//! The uploader's thread sleeps while frames are drawn and nothing is brought. Alone in its program:
//! it finds that thread by its name, which the uploaders of other tests would share.
#![cfg(target_os = "linux")]

use std::fs;
use std::thread;
use std::time::Duration;

use slime_gfx::{Gpu, Uploader};

fn gpu() -> Gpu {
    Gpu::new().expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers")
}

/// How many times the uploader's thread went to sleep, as Linux counts them: once after each wake.
fn sleeps() -> u64 {
    let tasks = fs::read_dir("/proc/self/task").expect("Linux lists the threads");
    let status = tasks
        .filter_map(|task| fs::read_to_string(task.ok()?.path().join("status")).ok())
        // Linux keeps 15 bytes of a thread's name.
        .find(|status| status.starts_with("Name:\tslime-gfx uploa"))
        .expect("the uploader's thread");
    status
        .lines()
        .find_map(|line| line.strip_prefix("voluntary_ctxt_switches:"))
        .and_then(|count| count.trim().parse().ok())
        .expect("a count")
}

#[test]
fn frames_that_bring_nothing_leave_the_uploaders_thread_asleep() {
    let gpu = &gpu();
    let uploader = Uploader::new(gpu, 64 << 10);
    // Until it waits.
    thread::sleep(Duration::from_millis(50));
    let before = sleeps();
    for _ in 0..50 {
        uploader.frame();
        thread::sleep(Duration::from_millis(1));
    }
    let woken = sleeps() - before;
    assert!(woken < 5, "woken {woken} times by 50 frames");
}
