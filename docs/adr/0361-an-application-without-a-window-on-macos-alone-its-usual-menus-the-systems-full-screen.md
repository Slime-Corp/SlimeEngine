# 0361. An application may stay open without a window on macOS alone; there, the usual menus and the system's own full screen

- Status: Accepted; supersedes in part
  [0324](0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)
  (the run ends with the last window, on macOS)
- Date: 2026-12-25

## Context

[M6d.7d2b](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7d2b--macoss-sizes-several-windows-and-an-application-without-one)
gives uwui's windows on macOS what they do elsewhere, on the layer of
[ADR-0342](0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md).
macOS differs from the other systems in three ways that a person sees:

- Its applications often outlive their last window: the icon stays in the Dock, the menu bar at the
  top, and a click on the icon opens a window again. ADR-0342 left that choice to each application.
- The menu bar is the application's, not a window's. Without one, ⌘Q, ⌘W and ⌘H do nothing.
- Full screen is a space of its own, which the system animates for about half a second. During it,
  macOS says that the window does not show, though it does.

## Decision

The first three are the owner's, of 2026-12-25.

**An application stays open without a window on macOS alone,** where it says so (`App::stays_open`,
no by default). Its last window closes as any other, told by `App::window_closed`; the interface
goes on without a target, and the GPU's device goes with its last surface. The Dock's icon, clicked
while no window is open, calls `App::reopened`, where the application opens one; a new device is
made for it. Quit ends it. On Linux and Windows, the run ends with its last window whatever the
application answers: nothing there would lead a person back to it.

**The menu bar holds a Mac's usual menus.** The application's: Hide, Hide Others, Show All, Quit.
*File*: Close Window. *Window*: Minimize, Zoom, Enter Full Screen, Bring All to Front, then the open
windows, which macOS lists. Their texts are English, as uwui's others are for now. A program that
gave AppKit a menu bar of its own keeps it. An application's own commands join them once uwui
declares actions ([ADR-0293](0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md)).

**The trackpad scrolls, with its momentum; pinch and rotation wait** for touch and gestures in uwui's
first stage, which gives them to every system at once.

**What is told while no window is open waits for the next one.** With every target removed, a
notification, a text for the clipboard and a read of it stay with the interface; the next target
that has a root becomes the active one and takes them, a notification's time counted from there.

**An agent attached acts on nothing while no window shows its mark.** It reads the interface; its
acts are refused until a window opens, since nothing would tell the person that an agent is there
([ADR-0321](0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)).

**Full screen, the zoom and the minimized window are the system's own,** asked of AppKit once the
host's turn is off the stack, as a window's showing is. Of full screen, the last wish alone counts:
AppKit refuses a change during another, so it is asked as the one under way ends. A window that the
host closes on its way there or back closes once it arrived. A zoom asked of a window that fills the
display or is minimized does nothing, on Windows too.

**A later window opens below and right of the one in use,** by AppKit's own step, as the system's
applications do.

**One type of the layer's core lends the host to the system's calls** (`lent`), for Win32 and AppKit:
the host reached within the wait alone, never within its own call, nor while a panic is held.

## Alternatives considered

- **Staying open on every system:** on Linux and Windows, a process that nothing shows and that a
  person cannot quit; a tray icon would answer it, which uwui does not have and Wayland has no
  protocol for.
- **Staying open by default on macOS:** a program that does nothing without a window, most on uwui,
  would stay for nothing.
- **Quit, Hide and Close alone in the menu bar:** what a person looks for in *Window* missing.
- **No menu bar until uwui declares actions:** ⌘Q dead until then.
- **Pinch and rotation now, on macOS alone:** a contract shaped by one system.
- **A borderless window over the display in place of full screen:** no animation to follow, but the
  Dock, the spaces and the menu bar behave as for no other application.

## Consequences

- An application that stays open must open a window in `App::reopened`, or its icon does nothing.
- The layer's requests on macOS come after the turn that made them: the window's state is told once
  the system changed it.
- `Window::set_maximized` and `Window::minimize` are asked on every system; X11's window manager may
  ignore them.
