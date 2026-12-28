# 0342. M6d.7d2 cut in two; uwui's layer on AppKit, through objc2; a window's size drawn within its change; macOS 15 at least, CI on macOS 26

- Status: Accepted; supersedes in part
  [0338](0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md) (the macOS that CI tests on)
- Date: 2026-12-24

## Context

M6d.7d2 opens uwui's windows on macOS
([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7d2a--one-whole-window-on-macos)), on a layer of uwui's own as on
the other systems ([ADR-0270](0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)).
The project has no Mac: GitHub's hosted ones alone run the code. Its design surveyed what other
layers do there, then tried AppKit on hosted machines of macOS 15 and 26, on 2026-12-24:

- AppKit holds the main thread in loops of its own while the person resizes a window, and may while
  they drag its title, unless macOS moves the window by itself. Its own run, `NSApplication`'s, for
  the whole run, is what macOS 27 is reported to ask for
  ([emacs-mac's 157](https://github.com/jdtsmith/emacs-mac/pull/157)); a posted event ends it.
- The view's display link ticks at the display's rate, during a resize too, and wakes nothing while
  paused. It asks for macOS 14.
- During a resize, images presented some at once and some within Core Animation's transactions held
  the thread for a second at a time. All of them within the transactions, with three images to draw
  into, never took above 15 ms; with two, they waited for a second too.
- `applicationShouldTerminate:`, refused, holds back the Mac's restart. The quit's own event says why
  the system asks it.
- Of the Macs that install [Homebrew's packages](https://formulae.brew.sh/api/analytics/os-version/30d.json),
  developers' alone, in the 30 days to 2026-12-24, 45 % run macOS 27, 37 % macOS 26, 13 % macOS 15 and
  2 % macOS 14. Every Mac with Apple's chips, the only ones that uwui supports
  ([ADR-0233](0233-uwuis-platforms-apples-chips-ios-and-the-tvs.md)), runs macOS 15. No hosted
  machine runs 14 any more.

## Decision

The first four are the owner's, of 2026-12-24.

**M6d.7d2 is cut in two.** M6d.7d2a, one whole window: opened, drawn, resized, hovered, at rest,
closed, the application quit and the session ended. M6d.7d2b, the rest: full screen, the zoom, the
minimized window, several windows, the trackpad, the cursor's shapes, the menu bar, an application
that stays without a window, macOS 27.

**The layer reaches AppKit through the `objc2` crates,** which wgpu's Metal already builds;
`objc2-app-kit` at their version is the one new crate. Each builds only the classes that the layer
names.

**The oldest macOS is 15.** On an older one, `run` fails and says so.

**Whether an application stays open once its last window closes is its own choice,** which M6d.7d2b
gives it, with the menu bar and the Dock's reopen without which it could be reached by nothing. Until
then, and by default after, the run ends with its last window
([ADR-0324](0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)).

**CI tests uwui on `macos-26`,** the owner's proposal: most people run it or its successor. Its
weekly run tests on `macos-15` instead, the oldest that uwui supports, which tells when code calls
what an older system lacks. The job stays one, the same crates' tests and the window's own.

**The layer's wait is AppKit's run,** for the whole run:

- *The host is turned* by an observer of the main run loop as it is about to wait, before Core
  Animation's own, where something came or the deadline passed; and at once from a window's new
  size. A turn never nests.
- *What the host asks of AppKit* that may call the layer back or run a loop, a window shown or
  brought to the front, is done from a source of the run loop once the turn is off the stack. A
  window that the host closes goes once no loop of AppKit's own runs on it and the person holds no
  button of the mouse's: macOS moves a window by itself, and one closed meanwhile, tried on macOS
  15, left the application without any event of the mouse. A press elsewhere holds it back too, its
  last image shown until the release.
- *A panic* in a call of AppKit's is held, the run ended, and the panic resumed after it.
- *Ending* stops AppKit's run and posts an event, and lets go of the button that holds a resize
  or a drag.

**A window's size is drawn within its change.** From a change's first notice to its end, the
first refresh of the display without a new size, once the person let go of the border, the view's own Metal layer presents
within Core Animation's transactions, every image of the change, the refreshes' too; each size turns
the host at once; one more image follows the end. The window's first image is drawn the same way,
before the window shows. uwui's surfaces keep three images to draw into, and wgpu waits for one
without a limit: of several sizes that come before Core Animation commits, the first draws at once
and the last just before the commit.

**A frame that finds its window hidden draws nothing, and the window holds its frames at once,**
until some of it shows again: wgpu answers so on macOS alone (`Acquired::Hidden`). Trying again a
moment later, as for an image that is late, would wake a hidden window once for nothing.

**The session's end is never refused.** A quit that the system asks as it restarts, shuts down or
logs off, or as it quits every application, gives the host its last call,
`Handler::session_ends`, then ends the process, as on Windows
([ADR-0320](0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)).
Any other quit, the Dock's, asks the application, which may keep its windows.

**The clock** is `CLOCK_MONOTONIC_RAW`, which counts sleep. AppKit's times, on the clock that does
not, are moved by the distance between the two, which only a sleep changes.

## Alternatives considered

- **Declarations of the project's own, or `cocoa` and `objc`:** Apple's signatures kept by hand, or
  crates that their authors deprecate.
- **A layer in Swift or Objective-C:** a second language and compiler, which a Linux machine cannot
  check.
- **macOS 14 as the oldest:** a system that no machine at hand can test, for no Mac more.
- **A loop of the layer's own that takes AppKit's events:** the host's turns simpler to order, but
  frozen in AppKit's own loops, and reported broken on macOS 27.
- **A display link of Core Video's:** a thread of its own, deprecated since macOS 15.
- **Images within transactions for the window's whole life:** no moment to change, but the main thread
  waits for the GPU's schedule at each image.
- **The property set for each size alone:** the mix that held the thread for a second.
- **One milestone:** the heaviest part of macOS in one session, its risks met late.

## Consequences

- An application on uwui opens on macOS. What waits for M6d.7d2b does nothing there yet:
  `Layer::set_fullscreen`, `set_maximized`, `minimize` and `set_cursor`.
- An exception of Objective-C's that AppKit throws ends the process: no code of the layer's catches
  one.
- A test posts the mouse's events and reads the example's threads, opened by the system as an
  application: started by CI's shell, its thread would run at the priority of a background task.
- GitHub gives `macos-26` as it gives `macos-15`: a job may find no machine
  ([`debt.md`](../debt.md)).

## Validation and reconsideration

Tried on hosted machines, whose display is of 60 Hz at a scale of 1: never on a display of 120 Hz, of
two scales, nor by hand. Reconsidered when macOS 27 runs the layer (M6d.7d2b), and when a Mac is at
hand.
