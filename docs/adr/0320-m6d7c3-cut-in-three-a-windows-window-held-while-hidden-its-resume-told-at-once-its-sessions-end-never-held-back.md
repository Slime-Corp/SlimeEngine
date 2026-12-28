# 0320. M6d.7c3 cut in three; a Windows window held while hidden, its resume told at once, its session's end never held back

- Status: Accepted; supersedes in part
  [0315](0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md)
  (the time suspended, which Windows may also tell from its notice of the suspend) and
  [0317](0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md)
  (M6d.7c's third part); superseded in part by
  [0325](0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md) (the cloak's hook, the run's)
  and by [0341](0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)
  (M6d.7c3b's frames just in time, and where they are measured)
- Date: 2026-12-12

## Context

M6d.7c3, "The images' times, a covered window, and the resume", is the last part of
[M6d.7c](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7c--windows) as ADR-0317 cut it: DXGI's statistics of the swap chain, a covered window told
and its frames held, Windows' notice of a resume through
[ADR-0315](0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md)'s
door, and the session's end told to the application ([`debt.md`](../debt.md)); each source and
behaviour put to the owner at its start.

The facts, read in the repository and in Microsoft's documentation and the current sources of
Chromium, Firefox, Zed's GPUI, Electron, Qt, SDL, GLFW and winit on 2026-12-12:

- **The images' times.** `IDXGISwapChain::GetFrameStatistics` works on a windowed flip-model swap
  chain since Windows 8; `GetLastPresentCount` ties a present to it. Microsoft says that its time is
  "approximately the time associated with the vsync interval", that "statistics are not reliable in
  many multiple monitor scenarios", and that systems with Hardware Flip Queue may need a `DwmFlush`
  before they update. None of Chromium, Firefox, GPUI, SDL or Godot reads them for a window: they
  take the last vertical blank's time. The swap chain is wgpu's, in `uwui-desktop`; wgpu-hal 30
  gives it (`dx12::Surface::swap_chain`) as a type of the `windows` crate, which ADR-0317 kept out.
  Fed to the host's pacing, any presentation turns on frames drawn just in time
  ([ADR-0309](0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)),
  whose miss is judged by the signal coming late; on Windows the signal is the next vertical blank,
  whatever became of the image, so a frame whose GPU work misses DWM's refresh is never seen
  missed, and the margin never widens.
- **A covered window.** Under the flip model `DXGI_STATUS_OCCLUDED` never comes, and Windows tells
  no window that others cover it: Chromium computes it from the windows' geometry, on a thread of
  its own with system-wide event hooks, in about 950 lines, after a history of windows wrongly
  found covered; Firefox ported it; SDL, GLFW, winit, Qt and GPUI tell no covered window. What
  Windows does tell, at no cost at rest: a window minimized, cloaked (on another virtual desktop,
  `DWMWA_CLOAKED` and `EVENT_OBJECT_CLOAKED`), the session locked (`WTSRegisterSessionNotification`),
  the session's display off (`RegisterPowerSettingNotification` of `GUID_SESSION_DISPLAY_STATUS`).
  With the display off, the driver's wait for the vertical blank returns at once, and the layer's
  timer at the display's period then keeps the frames going.
- **The resume.** `WM_POWERBROADCAST`'s `PBT_APMRESUMEAUTOMATIC` comes at each resume from sleep or
  hibernation. On machines of Modern Standby, which never leave S0, Windows sends `PBT_APMSUSPEND`
  only to a window registered by `RegisterSuspendResumeNotification` (Chromium's commit of
  2022-05-17, by a Microsoft engineer), and its Desktop Activity Moderator freezes desktop programs
  once the display is off. Whether the performance counter and the unbiased interrupt time part
  there, which tells the layer a resume today, is documented nowhere.
- **The session's end.** Windows asks each top-level window `WM_QUERYENDSESSION`, then tells it
  `WM_ENDSESSION`, and may end the process as soon as that returns, five seconds for each before
  its screen of the programs that hold the end back. A program that answers no holds nothing for
  sure: the person may "Shut down anyway", which Windows assumes after some seconds; an update's
  restart and `ENDSESSION_CRITICAL` force it. An installer's Restart Manager
  (`ENDSESSION_CLOSEAPP`) does not end the process after `WM_ENDSESSION`: the program ends itself.
  A console program that loads `user32` gets no `CTRL_SHUTDOWN_EVENT`. Microsoft's guidance: answer
  at once, save in `WM_ENDSESSION`, block only an operation that cannot be interrupted, with
  `ShutdownBlockReasonCreate`. Chromium and GPUI never hold the end back and end the process
  themselves in `WM_ENDSESSION`; Firefox, Qt and Electron let the program answer no.
- The host calls the application's `stop` after `uwui_windowing::run` returns, its window gone: at a
  session's end Windows may have ended the process before.

## Decision

The owner's decisions of 2026-12-12, one at a time, after a challenge of the first recommendations,
which changed two of them. Then the lead's within them.

**M6d.7c3 is cut in three**, each part in a session of its own:

- **M6d.7c3a — A window's life on Windows:** a hidden window holding its frames, the resume told
  at once, the session's end.
- **M6d.7c3b — The images' times on Windows:** DXGI's statistics, and frames drawn just in time on
  Windows, with a miss judged from the statistics' count of refreshes, which changes ADR-0309's
  rule there; measured on a GPU in the Windows virtual machine, which waits for the owner's next
  machine. Whether wgpu-hal's `windows` types may be used is put to the owner at its start.
- **M6d.7c4 — A window covered by others on Windows:** its geometry computed, as Chromium does; its
  tests in CI, a window of the test's own covering the example.

M6d.7c's "Done when" is met at the last of them. Until M6d.7c3b, Windows tells no image's time and
its frames start on the signal; until M6d.7c4, a window covered by others keeps drawing while it
moves.

**A hidden window holds its frames.** The layer holds the platform's signal while the window is
minimized, cloaked, its session locked, or its session's display off, each a reason of its own:
the signal asked while one holds is asked again once none does. The cloak is heard through a
WinEvent hook out of context, on the cloak's two events of the program's own windows, so that other
programs' cloaks wake nothing, filtered to the window and read again from `DWMWA_CLOAKED`; a window
opens uncloaked; the lock through
`WM_WTSSESSION_CHANGE`; the display through `PBT_POWERSETTINGCHANGE`, a dimmed display still shown.
A registration that fails is logged and leaves its reason unheard; each is undone before the window
goes.

**Windows' notice of a resume turns the loop at once.** The window is registered by
`RegisterSuspendResumeNotification`; `PBT_APMRESUMEAUTOMATIC` turns the loop, the window at rest
too. The time suspended is the clocks', as ADR-0315 has it; where they part by less than a second
after Windows told the resume, it is the host's time since Windows' last `PBT_APMSUSPEND`, a second
at least. The time of that notice is forgotten at each resume told, from the clocks or from Windows,
so that a resume is told once and no stale suspend is ever measured from. Both measures have one
home, `clock.rs`'s `Suspends`. Linux's rule is unchanged: its clocks alone.

**The session's end is never held back.** The layer answers `WM_QUERYENDSESSION` yes at once,
without asking the host. At `WM_ENDSESSION` that ends the session, once, it gives Windows a reason
(`ShutdownBlockReasonCreate`, "Saving its work") and calls the host through a new call of the seam,
`Handler::session_ends`, from the window's procedure: the host gives the application its `stop`
there, ends its crash record, and answers the process's exit status; the layer then withdraws the
reason and ends the process at once with that status (`TerminateProcess`, as Chromium does), no
library's handler of a process's exit run, as one could wait for a thread that Windows already
stopped. An installer's Restart Manager, which leaves the process to end itself, makes no such
call: the run ends as after a close allowed, the application stopped after the window closed and
dropped, its crash record ended after the device went. A session that ends while the host is not
lent to the procedure, within its own turn, is logged, and Windows ends the process without the
application's `stop`. `App::stop` gives Windows' limit there.

## Alternatives considered

On the images' times:

- **DXGI's statistics fed to the pacing now:** frames just in time on Windows at once, but missed
  refreshes unseen, statistics that may go stale and were never forgotten, against ADR-0309's rule;
  rejected for the cut.
- **No statistics at all,** as the field: nothing to build, but Windows' images shown up to a period
  later than Wayland's for good.
- **The statistics for the trace alone:** a measure of Windows' latency, for a dependency on
  wgpu-hal's COM types that ADR-0317 kept out.

On a covered window:

- **The signals alone, the geometry left as debt:** less code, but the card unmet for a window that
  others cover; the owner chose the geometry, in a part of its own.
- **The geometry computed only while frames run:** nothing at rest either, but the same delicate
  rules of which windows cover, and an image late by the check's period as the window shows again.

On the resume:

- **The clocks alone:** one rule on every platform, but a resume on Modern Standby, where the clocks
  may not part, perhaps never told.
- **The callback form of the registration:** no window needed, but a thread of Windows' that the
  documentation does not name; the layer has a window.

On the session's end:

- **The application may hold the end back,** through a new answer of uwui's: the person could cancel
  and save by hand, but its question stands behind Windows' screen, and an end forced afterwards,
  by the person, by Windows after some seconds or by an update, reaches an application that answered
  no without its `stop`: its work lost.
- **Leaving the end to Windows,** as before: the application's `stop` never called, its run counted
  as a crash.

## Consequences

- M6d.7c3a, M6d.7c3b and M6d.7c4 replace M6d.7c3 in [`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md).
- `uwui-windowing`'s `Handler` gains `session_ends`, which Windows' layer alone calls; on Windows the
  run's end no longer always calls `Handler::closing`.
- `uwui-windowing` on Windows uses `windows-sys`' remote desktop and power features, no new crate.
- A hidden window on Windows, on another virtual desktop, behind a lock or with its display off,
  wakes no more than a minimized one; a covered one draws while it moves, until M6d.7c4.
- An application's `stop` runs within five seconds at the session's end; work that needs more is
  lost when Windows ends the process. Registering the application for a restart after an update
  (`RegisterApplicationRestart`) is left for uwui's first stage ([`debt.md`](../debt.md)).

## Validation and reconsideration

Read: Microsoft's documentation of `GetFrameStatistics`, the flip model, `DXGI_STATUS`, the cloak,
`WTSRegisterSessionNotification`, the power settings, `WM_POWERBROADCAST`,
`RegisterSuspendResumeNotification`, Modern Standby, `WM_QUERYENDSESSION`, `WM_ENDSESSION`, the
shutdown changes of Windows Vista and the Restart Manager; the current sources of the programs
named. Not verified: whether the clocks part on Modern Standby; whether `PBT_APMSUSPEND` comes there
before the program is frozen; that a cloak by the shell reaches the hook; a real session's end. A
machine where a hidden window is held wrongly, or a session's end that loses an application's
`stop`, would justify reconsidering.
