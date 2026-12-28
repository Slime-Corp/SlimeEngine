# uwui's desktop host and its windowing layer

Concerns: `crates/uwui-desktop`, `crates/uwui-windowing`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How an application on uwui alone is run in windows of its own, on Linux, Windows and macOS. Two crates do it. `uwui-desktop` is the
*host*: it holds the interface, the GPU and the application. `uwui-windowing`, below it, is the *layer*: it speaks to the system.

## The layer

- **uwui speaks to each system itself:** Wayland through `wayland-client`, X11 through `x11rb`, Windows through `windows-sys`, macOS's
  AppKit through `objc2`. It thus reads every time and every protocol that the system gives; winit, the library that the
  engine uses, leaves some out.
  ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))
- **The layer gives events and takes requests.** It knows neither uwui's interface nor the GPU's device, and only the host uses it.
  The host speaks to no system itself but for the GPU. `scripts/check.sh` fails on a crate that breaks this.
  ([ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md),
  [M6d.7a2b1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7a2b1--the-seam-and-the-pointers))
- **No type of a system's library is in the host's public API.**
  ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))
- **What is no system's is written once, and tested without a window:** in the host, the pace of the frames, the rest, the
  application's run; in the layer, the run that calls the host back, the wakes, the termination.
  ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))

## The loop

- **The layer runs the system's loop and calls the host back,** with what came and with each frame's signal; the host makes its
  requests within those calls, and says when to wake it next. Windows, while a person moves or resizes a window, and AppKit, always,
  keep the loop to themselves: the layer then turns the host from within its wait, in the same order.
  ([ADR-0302](../../adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md),
  [ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **A call that the system makes reaches the host within the layer's wait alone,** never within the host's own call, nor while a panic
  is held. One type, `Lent`, keeps this for Windows and macOS.
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))
- **Opening a window never blocks the others.** `Layer::open` answers its name at once; the layer calls `Handler::opened` at a later
  turn, once the system gave the window its size.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **A window is destroyed after the host let go of it.** `Layer::close` waits for the end of the host's call; the layer then calls
  `Handler::closing`, where the host drops what it made on the window's handles, and only then destroys the window.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **The person's inputs are one list, in their order,** each naming its window.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))

## The application's windows

- **An application makes one call,** `run(look, window, app)`, which never returns. The host then calls its `App`: `start`, which may
  fail; `step`, after the events and before each frame, where the program reads its actions; `close_requested`; `window_closed`;
  `stop`. ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md),
  [ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **Every window is equal, the first included.** Each is named by its [target](targets.md), a number never used again. One asked
  open, by `Windows::open`, counts as open at once.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **A window that the person closes asks the application,** which may keep it open, as an editor with unsaved work does.
  ([ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))
- **The application is told each window that closes while the run goes on,** whoever closed it, before its target goes, so that it may
  keep what the window held.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **The run ends with its last window,** whoever closed it. `App::stop` comes last, every window's elements still whole: no target goes
  as the run ends.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **On macOS alone, an application may stay open without a window,** where `App::stays_open` says so; it says no by default. The GPU's
  device goes with the last window. A click on its icon in the Dock calls `App::reopened`, which must open a window, or the click does
  nothing; Quit ends it. On Linux and Windows, the answer changes nothing: nothing there would lead a person back.
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))
- **A termination signal is asked once, for the whole program:** SIGTERM, SIGINT, SIGHUP, or the console's Ctrl+C or Ctrl+Break on
  Windows. Allowed, the run ends; refused, every window stays open. [A second signal](errors.md) ends the process at once.
  ([ADR-0324](../../adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md))
- **What the application asks of a window is a wish:** full screen, maximized, minimized, brought to the front. The system may refuse
  it, as a window manager on X11 may; the window's state tells what it chose.
  ([ADR-0361](../../adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md))

## Not built yet

- **The engine's windows move onto the layer** at [its port onto uwui](../engine/following.md), Linux first; macOS after uwui's 1.0. The
  layer then gains what the editor needs, the cursor held and the mouse's raw motion; what games alone need stays in the engine's
  `slime-platform`. After uwui's 1.0, the layer has versions of its own.
  ([ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))
- **The hosts of the owner's shell and of its lock screen** will stand on this layer too. No milestone brings them yet.
  ([ADR-0266](../../adr/0266-uwui-targets-the-owners-shell-its-lock-and-login-screens-and-what-yuna-draws.md),
  [ADR-0270](../../adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md))

## See also

- [An application started in one call](start.md): its look, and the crate that will hold the call
- [When uwui's desktop host draws](frames.md), and [a device or a surface lost](gpu-loss.md)
- [The system's resume and the session's end](resume.md)
- What each system asks: [Linux](linux.md), [Windows](windows.md), [macOS](macos.md)
