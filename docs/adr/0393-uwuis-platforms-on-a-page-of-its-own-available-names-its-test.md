# 0393. uwui's platforms on a page of its own, where "available" names its test

- Status: Accepted; supersedes in part
  [0199](0199-uwuis-targets-tools-and-references-narrowed.md) (the matrix of platforms and functions)
- Date: 2026-12-26

## Context

[ADR-0199](0199-uwuis-targets-tools-and-references-narrowed.md) wants a matrix of uwui's platforms and
functions in its roadmap, each cell available, experimental, planned or not checked, which its CI follows.
[ADR-0353](0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)
names the platforms.

- winit published such a matrix by hand, and removed it in December 2024: "It easily becomes out of
  date." Rust, Node and CPython tie each of their levels to what CI runs.
- uwui's roadmap holds some 7,900 words, and direction rather than state.
- [`compositors.md`](../compositors.md) holds, for uwui's desktop host, twelve rows that a script compares
  with what it observes in five compositors: more detail than who asks "does it work on Windows?" reads.
- WebGPU, on 2026-12-26, is on by default in Chrome and Edge on Windows, macOS and most Android phones,
  and in Safari 26. Firefox on Linux and on Android lacks it, as does Chrome on Linux with an AMD GPU.
  Nearly nine Android phones in ten had Vulkan 1.1 or later in November 2025.

## Decision

The owner's decision of 2026-12-26.

**The matrix is a page of uwui's repository,
[`docs/platforms.md`](https://github.com/Slime-Corp/uwui/blob/main/docs/platforms.md),** one row for a
function, one column for each platform on which CI runs uwui's desktop host: Linux on Wayland, Linux on
X11, Windows, macOS. A platform where nothing runs yet, Android, the web, televisions and Apple's other
systems, takes one sentence, and its column once it runs.

**Four words:**

- *Available*: it works, and a test that CI runs there fails when it breaks. The page names the test, under
  the table.
- *Experimental*: it works in part, or no test holds it. A note says what is missing.
- *Planned*: it does not exist. The page says when.
- *Not checked*: it is written, and neither a test nor a person has tried it there.

A dash stands where a function has no meaning, or is left out, which a note then tells.

**Tools and delivery,** which ADR-0199 counted among the functions, have no row: neither exists yet, and the
roadmap gives their stages. Each takes its row when it comes.

**A cell rises in the change that brings its test.**

**CI follows the page.** Once the code is there, `scripts/check.sh` refuses another word, and an available
cell whose test no longer exists. That CI runs the test, and that it checks what the row says, stays the
review's to see. CI runs Linux, the series of compositors, Windows and macOS, and builds the web's core and
Android (ADR-0353).

**The compositors' rows of uwui's host follow on the same page,** compared by the script as today.

The page is written now, its tests named in this repository; M6d.11 brings the script's check and the
compositors' rows, and reads each cell again.

## Alternatives considered

- **One table of what is observed,** the compositors' widened to Windows and macOS: the strongest proof,
  but too detailed to read, and tests to adapt on two systems.
- **A table in the roadmap, kept by review,** as ADR-0199 had it: nothing to build, but what winit gave up.
- **Nothing before the public launch:** nothing to keep, but the sessions that port Slatty and Pluto would
  search the code for what works on Windows.
- **The page written from CI's results:** never wrong, but a tool to build for some fifteen rows.

## Consequences

- One script more, short, and one page to touch with each function added.
- A test renamed fails the check until the page follows.

## Validation and reconsideration

Read: the tests of uwui's desktop host and its layer, and CI's jobs that run them; the matrices of winit,
Flutter, Qt, Tauri, wgpu and Rust; WebGPU's state on its working group's page and Android's on Google's
dashboard. Not run: the tests, for this page. Another decision is justified if a cell is found wrong
although its test passes.
