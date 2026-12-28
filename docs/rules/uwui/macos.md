# uwui's windows on macOS

Concerns: `crates/uwui-windowing/src/macos`, `crates/uwui-windowing/src/appkit_pointer.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

What is macOS's own in the windows of [uwui's desktop host](desktop.md): how the code uses AppKit, Apple's library of windows,
how a window's size is drawn, and what a person finds in the menu bar and the Dock. It is the module `macos` of the crate
`uwui-windowing`, called the *layer*; the *host* above it is `uwui-desktop`. uwui does not support macOS yet: it is [built and
tested there](platforms.md), no more.

## Using AppKit

- **macOS 15 is the oldest that uwui runs on.** On an older one, `run` fails and says so.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **AppKit is reached through the `objc2` crates,** each built with only the classes that the layer names.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **The layer waits in AppKit's own run,** `NSApplication`'s, for the whole run: AppKit keeps the thread anyway in loops of its
  own, as while a person resizes a window. The host is turned from within it: when the main run loop is about to wait, if
  something came or a deadline passed, and at once when a window has a new size. A turn never starts within another.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **What may call the layer back is asked after the turn:** a window shown, brought to the front, zoomed, minimized or taken to
  full screen. The host learns a window's new state once the system changed it.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md),
  [ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))
- **A window that the host closes goes later,** once no loop of AppKit's runs on it, the person holds no button of the mouse,
  and it is not on its way to full screen or back; its last image shows meanwhile. A window closed while macOS drags it left the
  application without any event of the mouse.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md),
  [ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))
- **A panic within a call of AppKit's is held:** the run ends, then the panic goes on. An exception of Objective-C's is not
  caught, and ends the process.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **The clock counts sleep,** `CLOCK_MONOTONIC_RAW`. The times that AppKit gives are on one that does not: they are moved by the
  distance between the two.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))

## A window's size

- **A new size and its image show together.** While a window's size changes, every image is presented within *transactions* of
  Core Animation, by which macOS shows the window's new edge too; one presented at once between them would hold the thread for a
  second. Each size turns the host at once. The change ends at the display's first refresh without a new size, once the person
  let go of the border; one more image follows.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **The first image is drawn before the window shows,** within a transaction too.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))
- **A window keeps three images to draw into.** Of several sizes that come before Core Animation commits, the first is drawn at
  once and the last just before the commit: more would wait for a free image.
  ([ADR-0342](../../adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md))

## What a person finds

- **The menu bar holds a Mac's usual menus.** The application's: Hide, Hide Others, Show All, Quit. *File*: Close Window.
  *Window*: Minimize, Zoom, Enter Full Screen, Bring All to Front, then the open windows, which macOS lists. Their texts are
  English, as uwui's others are for now. A program that gave AppKit a menu bar of its own keeps it.
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))
- **Full screen, the zoom and the minimized window are the system's own.** Of full screen, the application's last wish alone
  counts: one made during a change is asked once that change ends. A zoom asked of a window that fills the display or is
  minimized does nothing, on Windows too.
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))
- **A later window opens below and right of the one in use,** by AppKit's own step.
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))
- **The trackpad scrolls, with its momentum.**
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))

## Not built yet

- **After uwui's 1.0:** the keyboard, the focus, the system's notice of a wake and the time when each image showed, at
  [M6d.7d3](../../plan/m6d.7d3.md); the bar in uwui's layout, at
  [M6d.7d4](../../plan/m6d.7d4.md). Until then, uwui reads no key there, and each window has
  AppKit's own title bar.
  ([ADR-0338](../../adr/0338-m6d7d-cut-in-four-uwuis-crates-tested-on-a-hosted-mac-the-channels-sockets-in-the-users-folder.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **Pinching and rotating on the trackpad** come with touch and gestures, at uwui's first stage, on every system at once.
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))
- **An application's own commands join the menu bar** once uwui [declares actions](../../adr/README.md#topics-without-a-page).
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))

## See also

- [uwui's desktop host](desktop.md): an application that stays open without a window, which macOS alone allows
- [The session's end](resume.md#the-sessions-end), and any other quit
- [When uwui's desktop host draws](frames.md): the signal of frames, a hidden window
- [What uwui's windows on macOS lack](../../debt.md), known debt
- [uwui's checks on macOS](repository.md#its-checks-on-macos)
