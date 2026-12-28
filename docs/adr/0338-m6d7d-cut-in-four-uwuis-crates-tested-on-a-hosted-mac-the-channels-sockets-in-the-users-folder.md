# 0338. M6d.7d cut in four; uwui's crates tested on a hosted Mac and compiled for macOS from Linux; the channel's sockets in the user's folder of caches

- Status: Accepted; supersedes in part
  [0016](0016-gpu-layer-with-wgpu.md) (wgpu's features); superseded in part by
  [0342](0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md) (the macOS that CI tests on) and
  [0353](0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md) (when M6d.7d3 and M6d.7d4 run)
- Date: 2026-12-24

## Context

M6d.7d, "macOS" ([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7d--macos)), holds an AppKit window, its frames on
the view's display link, the clock, the wake's notice, a CI job on macOS whose runner and scope it
designs, and `uwui-channel` on macOS, whose folder
[ADR-0321](0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)
left to it. M6d.7 itself was cut in six by
[ADR-0270](0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md).
The project has no Mac: GitHub's hosted ones are the only machines that run the code, and the checks
by hand are debt until one is at hand ([ADR-0233](0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md)).

The facts, read or measured on 2026-12-24:

- The same layer took Windows six milestones, and a seventh runs.
- A Linux machine compiles and lints every crate of uwui's for `aarch64-apple-darwin` with the Rust
  standard library alone: nothing in their tree compiles C for macOS.
- GitHub offers `macos-15` and `macos-26` on Apple's chips, free for a public repository; it drops
  `macos-15` on 2027-11-29. Their machines are virtual, with a paravirtual Metal device, which
  passes the canvas's tests on both.
- wgpu's `metal` feature was off in the workspace, by ADR-0016, so nothing drew on macOS.
- The system names a socket's peer through `getpeereid` and `LOCAL_PEERPID`, a process's executable
  through `proc_pidpath`, and the user's own folders through `confstr`. Neither the standard library
  nor rustix gives any of them; nix gives the first two.
- macOS keeps for each user two folders of mode 0700 under `/var/folders`: `T`, of temporary files,
  which `$TMPDIR` names by default, and `C`, of caches. The system may remove from `T` the files
  that nobody read for three days (`confstr(3)`), a running program's too, and cleans `C` at a safe
  start alone. Its last cleaner published, OS X 10.9's, spares a file that a program holds locked;
  today's is not published.
  A shell may set `$TMPDIR` to another folder, as `nix develop` does.

## Decision

**M6d.7d is cut in four,** the owner's choice of 2026-12-24, each part in a session of its own:

- **M6d.7d1 — uwui tested on macOS, its channel there.** The CI job, clippy for macOS from Linux,
  Metal built, `uwui-channel`'s sockets.
- **M6d.7d2 — macOS's window, frames and pointer.** AppKit's window and its requests, its scale, the
  loop and AppKit's own during a resize, the display link, the host's clock, the mouse, the wheel
  and the trackpad, the cursor's shapes, its closing, several windows.
- **M6d.7d3 — macOS's keyboard, and a window's life.** The keyboard, its layouts and focus; a window
  hidden or covered whole, the wake's notice, the images' times.
- **M6d.7d4 — macOS's bar in uwui's layout.**

M6d.7's "Done when" is met at M6d.7d4.

**CI tests uwui on one hosted Mac, `macos-15`,** its job `macos`: every crate of uwui's, its desktop
host with its channel for agents, and the two of the engine's that leave with it. The oldest macOS
that GitHub offers tells first when the code calls what an older system lacks. The engine's other
crates are not built there: macOS is no platform of the engine's
([ADR-0173](0173-the-platforms-of-applications.md)).

**`scripts/check.sh lint` compiles and lints the same crates for macOS on Linux,** as it does for
Windows ([ADR-0015](0015-platforms-and-ci.md)), so that what breaks macOS shows before a push;
`rust-toolchain.toml` brings the target. `cargo deny` checks macOS's crates too.

**wgpu is built with `std`, `parking_lot`, `vulkan`, `dx12`, `metal` and `wgsl`.** OpenGL, but for
`uwui-render`'s own feature, and WebGPU stay out. Metal is compiled on Apple's systems alone: Linux's
and Windows' builds are as they were.

**The channel on macOS is Linux's, but for what it asks of the system.** Both share one code: a
socket for each program in the folder `uwui-agents` of the user's, a lock beside it. On macOS:

- the folder lies in the user's folder of caches, asked of the system rather than of the
  environment, so that a tool and a program started apart name the same one. In `$TMPDIR`, which
  the plan named, nothing promises that a program's lock outlives three days, and without it `find`
  no longer sees the program;
- the peer's user and process, the executable's path and the folder come through `libc`, the owner's
  choice.

## Alternatives considered

On the cut:

- **The window first,** CI for the host alone: the example shown on a Mac sooner, but the heaviest
  part first, and the rest of uwui unchecked on macOS for longer.
- **Three parts,** CI, the channel and the window together: a session less, but a first part at risk
  of stopping midway.

On CI:

- **`macos-26`:** the version that the owner checks by hand, and the one that most people run; it
  tells nothing of an older system.
- **Both:** what neither tells alone, for twice the machines, of which GitHub gives five at once.
- **Clippy on the Mac:** the same lints later, on the scarcer machine.

On the dependency:

- **nix, beside libc:** the peer without `unsafe`, but libc still for the rest, and an API that
  changes at each release.
- **Declarations of the project's own:** no dependency, but Apple's signatures and constants kept by
  hand.

On the folder:

- **`T` with its files read each day:** a wake at rest, against
  [ADR-0271](0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md).
- **`~/Library/Application Support`:** never cleaned, but a long home folder leaves no room in a
  socket's 103 bytes.

## Consequences

- A change that breaks uwui on macOS fails in the lint, or in CI's `macos` job.
- Until M6d.7d2, `uwui-desktop` says on macOS that it has no windowing layer; its core is tested.
- The channel serves agents on macOS once a program shows them the person's prompt: tested there by
  its own tests, by hand once a window opens.
- An application in Apple's sandbox, as every one of the Mac App Store is, gets a folder of caches of
  its own: a tool outside does not find it ([`debt.md`](../debt.md)).
- The system names the process that last used the peer's end of a socket (`LOCAL_PEERPID`), where
  Linux names the one that connected: another only where a program handed its socket on, both the
  user's.
- A push waits for one of GitHub's Macs. GitHub gives up a job that found none in 15 minutes, of
  `macos-15` as of `macos-26` on 2026-12-24: the job fails without having run, and is run again
  (`CONTRIBUTING.md`, "Checks").

## Validation and reconsideration

Read: Apple's `confstr(3)`, and its sources of the folders and of their cleaner, as last published;
the crates' sources; GitHub's list of images; two reports of files gone from `T` (cmux's issues 25450
and 7028). Not checked: the cleaning itself, which takes three days, and an application in the
sandbox. `macos-15` replaced by GitHub's next oldest before November 2027, when GitHub starts to fail
its jobs on days that it announces.
