# 0322. A Windows window covered by others: Chromium's rule, borderless displays, a net while held

- Status: Accepted; superseded in part by
  [0325](0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md) (one cover's thread for the process)
- Date: 2026-12-13

## Context

[ADR-0320](0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)
cut M6d.7c4 from M6d.7c3: uwui's desktop host on Windows holds its frames while other windows
cover its window, the geometry computed on a thread of its own from Windows' events, as Chromium
does; which windows cover was left to be designed at the milestone's start
([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7c4--a-window-covered-by-others-on-windows)).

The facts, read on 2026-12-12 in the current sources of Chromium
(`ui/aura/native_window_occlusion_tracker_win.cc`, `ui/gfx/win/hwnd_util.cc` and the file's
history since 2018) and Firefox (`widget/windows/WinWindowOcclusionTracker.cpp`, a port of
Chromium's), and in Microsoft's documentation:

- **How they compute it.** A thread hooks out-of-context WinEvents: the foreground, a capture's
  end, a move or a resize, a minimize, a window shown, hidden or destroyed, a state changed, a
  cloak; a window's moves per process, only for processes that own a covering window, since the
  event comes for every object, the pointer included. 16 ms after the first event, 100 ms while a
  window moves, it walks the top-level windows from the topmost down, each covering window taking
  its rectangle from what is seen. The hooks live while a tracked window is not minimized.
- **Which windows cover** (`IsWindowVisibleAndFullyOpaque`): shown, not minimized, not
  click-through, not a tool window but the taskbar, layered only with an opaque alpha and no colour
  key, not of a complex region, not cloaked, not empty, not a popup but the taskbar and Chrome's
  own; topmost windows as any. Its rectangle is `GetWindowRect`, invisible borders included, a
  maximized window's within its display's work area. While Alt+Tab or the taskbar's previews show,
  every window counts as seen, so that its preview lives.
- **Their failures.** The history is a list of windows held while seen, each found by people: an
  event missed (a cover killed, a click on the taskbar, a display woken, an unlock), a popup counted
  (the file picker, reverted on 2026-11-11). Neither knows a translucent window drawn through
  DirectComposition, or with an acrylic backdrop, from an opaque one; neither knows that another
  program captures a covered window, which then shows frozen. Chromium's hold of its whole
  compositor is off by default: it stops a page's rendering.
- Microsoft: out-of-context hooks are delivered on the hooking thread, within its calls that read
  messages; events that queue faster than they are read lower USER's resources.

A design was drawn from them, then challenged; the challenge found among others that the layer's
own fullscreen window is a popup, whose events the rule would drop, and that nothing caught a
missed event.

## Decision

The owner's decisions of 2026-12-13, one at a time, after the challenge. Then the lead's within
them.

**Which windows cover: Chromium's rule, hardened, and a borderless window that fills its
display.** A window covers that is shown, not minimized, not click-through
(`WS_EX_TRANSPARENT`), not a tool window but the taskbar (`Shell_TrayWnd`), layered only with an
alpha of 255 and no colour key, its attributes readable, of no region or of a rectangular one, not
cloaked, without an acrylic backdrop (`DWMSBT_TRANSIENTWINDOW`), not empty; topmost as any. A popup
covers only as the taskbar, or as a borderless window that fills its display: its rectangle the
display's own, not topmost, not layered, with its redirection bitmap, of no class of the shell's
(Alt+Tab's and the taskbar's previews, Windows 11's views of the tasks, `CoreWindow`), in the
foreground; such a window's events, as the taskbar's, are never dropped. What a window hides is its
frame (`DWMWA_EXTENDED_FRAME_BOUNDS`), without its invisible borders, else its rectangle; within
its region; a maximized window's within its display's work area. The window followed is covered
once nothing of its client area within the displays is left.

**A net while held.** While the window is held as covered, the windows are walked again a quarter,
a half and a whole second after the hold, then every two seconds; each event's walk starts the
series again. A missed event costs two seconds of a frozen image at most, for one walk every two
seconds while an application that wants to draw is covered.

**`UWUI_COVERED_DRAWS`**, set to a value neither empty nor `0`, starts no thread: a covered window draws, the
other reasons that hide it holding still. A person whom a wrong hold stops has a way out at once;
the application's own choice waits for uwui's first stage.

**The lead's, within them:**

- A thread per window (`uwui cover`), aware of each display's scale, posts the window a message of
  the layer's own as its verdict changes and keeps the verdict where the window reads it at each
  ask of the signal; the window holds its signal for a fifth reason, `Covered`. The thread ends
  before the window goes, and its end, a panic's too, leaves the window seen.
- **The hooks live only while the host draws** and nothing else hides the window: set as the host
  asks a frame, gone as the layer waits with no frame asked or held and no deadline within a
  second, or as another reason hides the window; frames drawn just in time, or on an interface's
  timer as a caret's blink, keep the window watched across their waits. The verdict lives with them: at rest the window is seen, and the first walk of
  the next watch comes at once.
- The hooks skip the program's own events. The window's own changes come from its procedure: its
  activation, a move, a size or a change of order (`WM_WINDOWPOSCHANGED`), the person moving or
  sizing it, the pointer on it while held, a resume, the displays changed.
- A hold waits for two walks a quarter of a second apart at least, so that a window fading in has
  drawn; what can only uncover releases at once, then walks: a covering window hidden, destroyed,
  minimized, cloaked or moved by the person, the window's own changes, the previews shown. While
  the previews show or the person moves the window itself, it is never held; a window that the
  person moves is left out of the walk.
- Events are filtered as Chromium filters them, with three more: a top-level window shown counts,
  a window's hide or destroy counts only where it covered at the last walk, and a window's move
  counts only where it may change what covers. Windows' moves are heard for the processes of the
  windows that covered at the last walk, 64 at most.
- A walk that cannot tell answers seen: no display, an empty client area, the window not found
  among the windows, more than 256 rectangles left.
- The rules, the walk's geometry, the events' meaning and the watch's states know Win32 by its
  numbers alone (`win32_cover`), tested on every platform; the thread reads Win32.

## Alternatives considered

On which windows cover:

- **Chromium's rule alone,** every popup left out: proven, but a borderless game or video, the most
  common window that covers another for long, would leave the window behind drawing; the owner
  chose to count it, with the guards above.
- **A stricter rule,** without topmost windows nor those without a redirection bitmap: almost no
  wrong hold, but most current programs, Chromium's own windows among them, would then cover
  nothing.
- **Frames slowed rather than held,** as Chromium's `throttle` mode: a wrong hold becomes a slow
  image, against the bar's "nothing draws while there is nothing to do".

On a missed event:

- **Events alone,** as Chromium: no walk without an event, but a missed one freezes a seen window
  for as long as no other comes.

On a way out of a wrong hold:

- **An option of the host's API:** cleaner for an application, for its own captures or a game that
  must go on, but an API that nothing uses yet, and nothing for the person.
- **Nothing,** as Chromium and Firefox: no recourse until the rule is fixed.

Of the lead's:

- **Hooks for the window's whole life,** as Chromium: the thread then wakes at every other
  program's event while the application rests.
- **One thread for the process,** as Chromium: one walk for every window, but the layer opens one
  window until M6d.7e, which takes it up.

## Consequences

- `uwui-windowing`'s Windows layer gains the cover's thread and `Hidden::Covered`; no new
  dependency or feature of `windows-sys`.
- A window that others cover whole draws nothing on Windows, a quarter of a second after it is
  covered; a window partly seen draws. At rest, nothing more runs.
- A window seen through a translucent window that Windows calls opaque, drawn through
  DirectComposition or with a redirection bitmap's alpha, is held while seen; so is one that
  another program captures. `UWUI_COVERED_DRAWS` keeps such a window drawing
  ([`debt.md`](../debt.md)).
- A borderless window that fills its display, in the foreground, counts as covering: a surface of
  the shell's or an overlay of the same shape, not among the classes known, would hold a window
  seen through it, for two seconds at most once it is no longer in the foreground.
- M6d.7e, several windows, moves to one cover's thread for the process, one walk deciding every
  window.

## Validation and reconsideration

Read: the sources and documentation named above. Reviewed: the design, by a challenge, whose
findings changed it. Tested: the rules on every platform; on CI's Windows runner, windows of the
test's own read as the rule reads them, and the example covered, partly covered, under a
translucent window, hidden and shown again, and closed. Not verified: the classes of Windows 11's
shell surfaces and Game Bar, Windows Terminal at an opacity, a borderless game, several displays, a
display's scale, a real person's Alt+Tab; the cost of a walk among a thousand windows. A census of
those windows in the Windows virtual machine, a seen window held, or a walk that costs more than a
frame would justify reconsidering.
