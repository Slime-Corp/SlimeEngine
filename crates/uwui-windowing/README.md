# uwui-windowing

The platform layer of uwui's desktop host: its windows, a person's input with its times, and the
platform's signal of frames, given to the host above it, `uwui-desktop`. It knows neither uwui's
interface nor the GPU
([ADR-0279](../../docs/adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md)).
It speaks each platform itself, not through winit: Wayland through `wayland-client`, X11
through `x11rb`, Win32 through `windows-sys`, its text services through `windows`, and AppKit
through `objc2`'s bindings
([ADR-0270](../../docs/adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md),
[ADR-0311](../../docs/adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md),
[ADR-0317](../../docs/adr/0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md),
[ADR-0342](../../docs/adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md)).
It leaves with uwui at M6d.11, under the same name and MIT OR Apache-2.0
([ADR-0407](../../docs/adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)), and becomes a crate that others use after uwui's 1.0, when the engine moves
onto it.

## Role

- Runs the platform's loop and calls the host back
  ([ADR-0302](../../docs/adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md),
  [ADR-0324](../../docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)):
  `run(opening, handler)` opens a first window, `WindowId::FIRST`; the host opens more on the
  `Layer`, `open(opening)`, which names the window at once. Around each turn, the layer calls
  `Handler::opened` with the raw handles of each window that the platform sized since, never
  blocking one window on another's round trip with the platform, then `Handler::turn` with what
  `Happened`, then `Handler::closing` for each window that the host closed in those calls
  (`Layer::close`), destroying it once that returns; as the run ends, `Handler::closing` for each
  window still open. The host answers each turn with a `Control`, when to call it again, and makes
  its requests on the `Layer`, window by window: the title, minimum size, fullscreen, activation,
  cursor, a maximize, a minimize; where the host draws the bar, a move, a resize, the window's
  menu, and the frame's shape before each image, which answers the image's size with its margins,
  all of which X11's and macOS's layers leave, their system drawing the bar, and Windows' too,
  Windows moving and resizing the window by the host's bar itself; and the
  platform's signal asked before each present, which numbers the window's image;
  `Happened` tells the inputs in their order, each naming its window, and for each window its size
  and states as the platform configures it, who draws its bar, whether the platform keeps a frame
  of its own around it and what the platform allows (`Configured`), and when its images showed
  (`Presentation`), with the display's period, where the platform says it. On Windows, the layer
  asks the host what a point of its bar is (`Handler::point`), from within its wait, as the
  pointer moves there.
- Gives a person's input as `Input`, in the window's physical pixels from its image's top left, a
  frame's margins included: each pointer named, the mouse
  pointer 0, each finger of a touch screen a pointer of its own, named anew at each touch, a pen
  the mouse's pointer until uwui's first stage, on Windows from its own messages, on Linux where
  the system gives it as a mouse; the wheel; the keys, modifiers and focus. Each event's time is
  the platform's, anchored on the host's clock, or Windows' performance counter's, the host's own,
  or its reception's (`uwui-time`).
- Holds a *core* that knows no platform, tested without a window on every platform: `running`,
  the run that every layer shares, which tells the host each window opened before its turn and
  each window closed after it, drops the host before the windows, so that what it made on a
  window's handles goes first, and calls `Handler::closing` however the run ends but by a
  panic or by the session's end on Windows and macOS, which calls `Handler::session_ends` instead and ends the
  process, checked on a fake platform; `anchor`, the
  platform's times of events placed on the host's clock by the fastest reception of a sliding
  window ([ADR-0227](../../docs/adr/0227-the-time-that-motion-reads.md)); `wake`, the waker that
  turns the loop from any thread and the termination signals, SIGTERM, SIGINT and SIGHUP, and on
  Windows the console's Ctrl+C and Ctrl+Break, each turning it once however many come before it turns; a second signal, half a second or more after
  the first, ends the process at once with `EXIT_TERMINATED`, for a host that no longer ends
  ([ADR-0306](../../docs/adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md)).
  A platform whose system holds the thread in a loop of its own, as Win32 while the person moves or
  resizes a window, and AppKit for the whole run, turns the host from within its wait.
- Chooses its layer on Linux as it starts: Wayland's where `WAYLAND_DISPLAY` or `WAYLAND_SOCKET`
  names a compositor that opens the window, else X11's where `DISPLAY` names a server.
- Holds Wayland's layer, on Linux (`wayland`): its loop on `rustix`, one `poll` on the compositor's
  socket, an eventfd that wakes it, a timerfd on `CLOCK_BOOTTIME`, the host's clock, and the
  kernel's notice of a resume, a timerfd that the kernel cancels as the system resumes or its clock
  is set (`wait`, `clock`), which X11's layer shares; a resume told once in `Happened::resumed`,
  with the time suspended, measured from the host's clock against one that stops in a suspend
  ([ADR-0315](../../docs/adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md));
  each window an xdg-shell toplevel, its bar through xdg-decoration where the compositor draws one,
  else the host's, whose height it adds to the window's sizes, so that they stay the content's; its
  states and `wm_capabilities`, a size left to the window given back as it was last floating; a
  move, a resize, the window's menu on the serial of the pointer's press on the window, the mouse's
  last or a finger's touch, sent at once, a finger leaving as the compositor takes its touch; a
  maximize and a minimize ([ADR-0326](../../docs/adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md));
  each window's frame callback as its signal; when each image showed, through `wp_presentation`,
  its time placed on the host's clock from the compositor's (`clock`), the display's period the
  current mode's of the output that the image was in step with where the compositor tells none; the
  pointer, `wl_touch`'s fingers and the keyboard with its repeat, which Wayland leaves to its
  clients, each event given to the window whose surface the compositor names; the cursor's shapes
  through `wp_cursor_shape_v1`, each window's own; each window's scale, fractional through a
  viewport, else an integer one; the shape of the frame that the host draws (`Layer::set_shape`),
  its margins within the surface, whose size is rounded once at the scale, the window's geometry,
  an input region of the window and its edges' reach, and an opaque region of the window less its
  rounded corners, which go with the scale just before the present, so that the commit of the
  image drawn for them carries them
  ([ADR-0328](../../docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md));
  activation through `xdg_activation_v1`; the outputs followed as
  they come and go, and one seat, the first that the compositor names, another taken as it goes.
- Holds X11's layer, on Linux (`x11`): two connections of libxcb, its own, which makes the windows
  and reads every event, each given to the window that it names, and Vulkan's driver's, which the raw handle names and the loop never
  reads, so that no other thread drains the socket that it waits on; the window and its requests
  through ICCCM's and the extended window manager hints' properties and messages; its frames on
  Present's notices of the window's CRTC, or a timer of its own at the display's rate where the
  server gives no Present; when each image showed, where the driver presents through Present; the
  display's period from RandR; the signal held while the window is unmapped or covered whole, and
  a frame asked when the server says that it lost the window's image; the pointer and its wheel,
  touch from XInput 2.2 and the keys through XInput2, with the server's times, and the server's
  own repeat; the keymap read through libxkbcommon-x11 and followed through XKB's notices, as the
  modifiers, these while the window holds the focus, each key translated in its own event's state;
  the focus, the window's own, or the server's above it, following the pointer or on an ancestor,
  while the pointer lies over the window, read from the server at each focus event, and lost while
  another client grabs the keyboard; the
  cursor's shapes from the person's theme, else the core cursor font; the scale from the X
  resources' `Xft.dpi`, read again as the window takes the focus; the loop turned only for events
  that tell the host something
  ([ADR-0313](../../docs/adr/0313-x11s-keyboard-through-xinput2-and-libxkbcommon-x11-its-cursor-themed-its-scale-from-xft-dpi.md)).
- Holds Windows' layer (`windows`): several Win32 windows of its own class, each aware of each
  display's scale (per-monitor awareness, its second version), opened at its logical size times
  that scale, which follows the display that holds it, a later one beside the window in use, on
  its display, taking the focus but during a move, a resize or a menu of the program's; its title,
  smallest size, filling its display without borders and coming back at its place, at the size in
  logical pixels that it had there, at the scale of the display that then holds it, brought to the
  front or flashed; where the host draws the bar, Windows' caption taken out of the frame, its
  borders on the sides and bottom, DWM's shadow, and Windows 11's rounded corners and thin border
  kept, the client's top below DWM's visible border, or, maximized, below the frame that overhangs
  the display and clear of an auto-hidden taskbar, the bar's height added to its sizes, its hit
  test answered on the bar from the host's answer, its caption and top edge then Windows', which
  move, snap, maximize by a double click and resize, a press there told to the host first, its
  buttons answered by Windows' codes of its own, so that Windows shows Snap Layouts on the button of
  maximizing, but the host's still: what the mouse, a finger or the pen does there, which Windows
  tells outside the client area, told as the window's input, a press holding the mouse's capture
  ([ADR-0339](../../docs/adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md)); the
  system's menu shown by the layer at a secondary click on the caption, a maximize, a restore and a minimize posted as the system menu's commands, its
  activation told, no title bar of Windows' given to a screen reader
  ([ADR-0334](../../docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md));
  its closing told to the host, its state held by each call of its procedure, so
  that it is destroyed at once, from within its own drag too; the run's state apart from each
  window's; the loop on Win32's messages, where a wake, the deadline, a display's refresh and a
  window's cover each come as a message of the layer's own to a window of messages alone, which
  lives for the run, so that Win32's modal loop of a move, a resize or a menu turns the host too,
  every window drawing during a drag of one, and a wake reaches the program whatever window closed
  ([ADR-0325](../../docs/adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md));
  within a modal loop, a turn that such a message asks waits on a timer while input waits, which
  Windows reads after posted messages
  ([ADR-0329](../../docs/adr/0329-the-hosts-windows-job-made-reliable-a-pools-release-watched-again-turns-within-a-drag-yield-to-input.md));
  frames on the vertical blank of the display that holds each window, waited for through the
  display driver's `D3DKMTWaitForVerticalBlankEvent` on one thread for each display in use, only
  while a window asks, a timer at the display's period where the wait fails or returns at once, as
  with the display off; the signal held while the window is minimized, cloaked (on another virtual
  desktop, through one WinEvent hook on its own process's cloak events), its session locked or its
  display off, each a reason of its own; the mouse's moves,
  buttons and wheel with their messages' times, its capture while a button is held, its leaving,
  which it does not tell while the pen lies near the window; touch and the pen
  through Windows' pointer messages, each point at the time of the performance counter that
  Windows stamps it with, each finger a pointer of its own and the pen as the mouse, its contact
  the primary button, a finger or the pen that another window takes or that Windows cancels
  leaving without a release, those messages answered so that Windows makes no mouse message of
  them, and a mouse message that it still marks as made of them dropped; a touchpad's pointer left
  to Windows, which gives it as the mouse; the system's cursors; the keys, from their messages,
  their text from `TranslateMessage`'s, the person's layout read into a table through
  `ToUnicodeEx` without touching the system's dead key, again as it changes, dead keys, kept as
  the focus moves to another window, AltGr told
  neither Control nor Alt, its Control that Windows adds left untold, both Shift keys apart, the
  modifiers from Windows' own state of each key, Alt and F10 kept from the system's menu but
  Alt+Space, the focus
  ([ADR-0318](../../docs/adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md));
  the host's clock, the performance counter, which counts sleep, against the unbiased interrupt
  time; Windows' notice of a resume, registered for, turning the loop at once, the time suspended
  from the clocks, else from Windows' notice of the suspend; the session's end never held back,
  `WM_QUERYENDSESSION` answered yes, `WM_ENDSESSION` giving the host its last call,
  `Handler::session_ends`, within the message, a reason shown on Windows' screen meanwhile, then
  the process ended at once with the host's status (`TerminateProcess`), but for an installer's
  Restart Manager, whose end ends the run without that call ([ADR-0320](../../docs/adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md));
  the signal held while other windows cover all of a window, which one thread for the process
  (`cover`) computes while the host draws, its hooks of other programs' window events gone at
  rest: it walks the windows above each window, the program's own among them, each that covers by
  Chromium's rule, or a borderless window that fills its display, taking its frame from the
  window's client area within the displays, each window telling it its own changes;
  holds once two walks some time apart agree, releases at once on what can only uncover,
  walks again while held against a missed event, and answers seen where it cannot tell;
  `UWUI_COVERED_DRAWS`, set neither empty nor `0`, starts no such thread ([ADR-0322](../../docs/adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md)).
  It tells no image's time: the host above reads it from the swap chain, and places it on its clock
  through `performance_count` ([ADR-0341](../../docs/adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)).
- Holds macOS's layer (`macos`), on AppKit, from macOS 15
  ([ADR-0342](../../docs/adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md)):
  the windows, each with AppKit's own title bar, at its display's scale, a later one below and right
  of the one in use; the layer's wait is AppKit's own run, `NSApplication`'s, and an observer of the main run loop turns the host as the loop is about
  to wait, within AppKit's loops of a resize or a menu too; a wake and the deadline come to that
  loop. What the host asks of AppKit that may call the layer back, a window shown, brought to the
  front, zoomed, minimized or taken to full screen, is done once its turn is off the stack, a wish
  of full screen once the change under way ends; a window closed goes once no loop of AppKit's own
  runs either, the person holds no button of the mouse's, and it is not on its way to full screen or
  back. Its frames follow the display's link of
  the view, paused while no image waits for it, made again as the window shows. A window's size is
  drawn within its change: each size turns the host at once, its image presented within the same
  Core Animation transaction as the window's new edge, and so is the first image, before the
  window shows. The mouse's moves, buttons, Control's among them, and wheel, by lines or pixels,
  each at AppKit's time on the host's clock, a trackpad's momentum as its scroll; the cursor's
  shapes, the system's. Its closing told to the host. The menu bar, a Mac's usual menus, unless the
  program gave AppKit one; the application opened again without a window told
  (`Happened::reopened`); Quit, the Dock's or the menu bar's, told as a termination
  ([ADR-0361](../../docs/adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md)); the session's end, a restart, a shutdown or a log-off, never refused:
  `Handler::session_ends`, then the process's end. A panic in a call of AppKit's ends the run, then
  is resumed.
- Holds the host lent to the system's own calls (`lent`), for Windows' and macOS's layers, which it
  calls back from within their wait: reached within the wait alone, never within its own call, nor
  while a panic of one of those calls is held for the wait to resume.
- Holds the translation of macOS's mouse (`appkit_pointer`), which knows AppKit by its numbers
  alone, so that every platform compiles and tests it.
- Holds the rules of a window covered by others on Windows (`win32_cover`), which know Win32 by its
  numbers alone, so that every platform compiles and tests them: which windows cover, what is
  left seen of the window, what Windows' events mean for it, and when it is held.
- Holds the translation of Windows' keyboard (`win32_keys`), which knows Win32 by its numbers
  alone, so that every platform compiles and tests it: Win32's messages of the keys, Windows'
  state of the modifier keys at each and the layout's table in, `slime-input`'s keys, modifiers
  and focus out.
- Gives the clipboard's text, on Wayland, X11 and Windows (`Layer::write_clipboard`,
  `Layer::read_clipboard`, answered in `Happened::clipboard`;
  [ADR-0379](../../docs/adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md),
  [ADR-0384](../../docs/adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md)):
  every read asks the system, the program's own copy included. The core holds what a text is
  (`clipboard`): its line breaks, its end, the most that is read. Wayland's goes through the seat's
  data device, its pipes moved within the loop's wait; X11's through the selection `CLIPBOARD`
  (`x11::clipboard`), event by event within the same wait, a long text in pieces. On both, each
  transfer has its end whatever the other program does (`transfer`), and as the run ends well, the
  layer lets a desktop read a fresh copy, a second at most. Windows' is given whole at once, tried
  again while another program holds the clipboard, and read on a thread that ends with the read.
- Gives a field's input method, on Wayland and Windows (`Layer::start_text`, `Layer::update_text`,
  `Layer::stop_text`, `Input::Text`;
  [ADR-0387](../../docs/adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md),
  [ADR-0389](../../docs/adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md)):
  the host tells the field, the layer gives the method's edits whole. The core holds the contract and
  cuts the text told (`text`); Wayland's rules, tested without a compositor, go through
  `text-input-v3` (`wayland::text`): one input ended before the next starts, nothing told twice, a
  secret's text never. Windows' go through its Text Services Framework (`windows::text`), started
  with the first field: a store answers it from a copy of the field (`win32_text`, tested on every
  platform), never reaches the host, and gives a secret to no method.
- Serves screen readers on Linux and Windows (`readers`, `readers::unix`, `windows::reader`;
  `WindowHappened::reader`, `Layer::update_reader`, `Layer::reader_space`;
  [ADR-0397](../../docs/adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md)):
  each window holds AccessKit's adapter, made before it shows, for AT-SPI or UI Automation. The layer
  answers alone until the host gives a tree, keeps what readers ask and wakes the loop, 256 actions at
  most a turn; tells the adapter the focus, and on X11 the window's place on the screen, read only while
  one reads. It catches AccessKit's panics, in any call on Linux, as an event is announced on Windows.
- Holds the keyboard's code of libxkbcommon, Linux's (`xkb`): the platform's keymap, as a text on
  Wayland or read from the X server, its state, the compose tables of the person's locale, each
  key turned into `slime-input`'s `KeyEvent`.

What waits for its milestone: on macOS, the keyboard, the focus, the wake that the system tells
and the clipboard (M6d.7d3); screen readers.

## Entry points

`run`, `Handler`, `Layer`, `WindowId`, `Happened`, `WindowHappened`, `Configured`, `Input`,
`Edge`, `BarButton`, `Region`, `ReaderAsked`, `Reads` and `Opening`: the crate's rustdoc.

## Tests

`cargo test -p uwui-windowing` runs the core's tests on every platform, among them the windows
opened and closed around each turn on a fake platform, from within a wait too, the rules of a covered
window on Windows (which windows cover, the walk's geometry and its answers where it cannot tell,
the events' meaning, the hold confirmed, released and walked again), and the translation of
Windows' keyboard, on layouts that the tests write: dead keys, AltGr and its Control, both Shift
keys, the repeats, the scan codes' exceptions, a program's characters and their surrogates, the
keys that Windows tells by their release alone, text without a press, Alt+Space and Alt+F4, the
focus, the modifiers, and the keys found up at a turn; and the translation of macOS's mouse, a drag
past the window's edge, a release that never came, Control's button, a window that closes once
macOS has ended its drag. On Linux, it runs the
keyboard's, on layouts that libxkbcommon compiles from its rules, and the translation of the
compositor's pointer, touch and keyboard events, without a compositor, each given to its window,
a configure's states and the compositor's capabilities read, a frame's regions and its image
rounded once with its margins, the serial of the press that a move
or a resize names, a finger leaving as the compositor takes it,
the pointer, the keyboard's focus and each finger following theirs, a window closed forgotten;
X11's pointer, its wheel, keys, focus window by window, touch, scale, cursor's theme, its frames' signal and the display's period, without
a server; the time suspended that tells a resume, and the kernel's notice armed, read from
`/proc/self/fdinfo`, ending the wait and armed again; the clipboard's text, its line breaks and its
end, and its transfers on pipes: long, silent, endless, given up, too many. One test, ignored elsewhere, sets the clock
through `sudo` to make the kernel cancel the notice: CI's headless job alone runs it, on its
throwaway runner, with `UWUI_TEST_SETS_CLOCK=1`; a real suspend is checked by hand. Tests that
compose dead keys read the tests' own compose file, `tests/compose/Compose`, never the
developer's: each runs itself again in a process of its own whose `XCOMPOSEFILE` names it.

On Windows, the same command runs the core's tests, the clock's, the host's regions of its bar
as Windows' hit test codes, the host asked what a point of its bar is from within the wait alone,
the mouse's messages translated
and the capture they keep, those of a button of the host's bar told as the client area's, its
leaving told once whichever way the pointer goes, a contact there followed until it lifts, a mouse message made of touch or the pen known by its signature, touch's
and the pen's pointer states translated, each point's time, the size in logical pixels that a
window comes back at as it leaves its display, the keyboard's translation's numbers checked
against `windows-sys`'s, the tables of the French, German and United States' layouts, each loaded
without being made the person's and unloaded where the session did not hold it before, the French
one's dead `^`, the German one's AltGr and its `@`, the signal's judgement of a vertical blank and
its grid, which the blank takes back from the timer, a timer's due time and its arming again for
what remains, an output's opening again for a new monitor or changed displays, a refresh given to
the windows that asked it alone, and never to one whose signal is held, a later window's place
beside the window in use, Win32's modal loop turning nothing while a panic is held, a window closed
within its own modal loop leaving none counted, the reasons that hide a window and the signal asked again
once none does, the display's state read from Windows' notice, a resume's notice ending the wait,
the session's end answered yes and handed to the host once, the run ended at an installer's end
without the host's call, and nothing handed within the host's own turn or before a wait, the rule's numbers checked
against `windows-sys`'s, windows of the test's own read as the rule reads them (framed, minimized,
click-through, a tool window, layered translucent and opaque, a small popup, cloaked, of each kind
of region) and one covered by a topmost window, then seen once it moves, and the display driver's own wait for the primary display's
vertical blank, which needs a display: it fails in a session without one, a service's or one over
SSH. The calls of Win32 around those translations, a pointer's state read and the window's
placement given back, no unit test makes: a touch screen, a pen and a display's scale changed are
checked by hand ([`PLAN.md`](../../docs/PLAN.md#checks-by-hand-waiting-for-the-owner)).

The window itself is tested through the host above it, by `uwui-desktop`'s `rest` tests in the
series of compositors, X11's under Xvfb, and by its `windows` and `macos` tests on the desktops of
CI's Windows and macOS runners. There too, `env -u WAYLAND_DISPLAY cargo test -p
uwui-windowing --test x11 -- --test-threads=1`, with `XCOMPOSEFILE` naming `tests/compose/Compose`
and `DESKTOP_STARTUP_ID` a start's id that holds a quote and a backslash, watches X11's window as
another client sees it. It needs an X server of its own that `DISPLAY` names, never the person's:
it sets the server's keymap, focus, pointer and X resources, and leaves the resources as it found
them. It checks:

- the fullscreen hint without a window manager and with one, the pings, the start's end;
- the signal held while hidden, a present told across a resize, the fallback from a Wayland
  compositor that does not answer;
- keys typed through `xdotool`, their repeat, a keymap changed, a dead key composed, Caps Lock
  locked, the modifiers told released as the focus leaves, a key's own modifiers kept through a
  long turn;
- the focus as other clients move it, through `PointerRoot`, the root window and a window
  manager's frame, as they grab the keyboard or the pointer, and as the host turns late, every key
  coming while the window is told focused;
- a click, the wheel, Shift or a status written on the root window elsewhere turning nothing, and
  a close asked, the frames' signal, an exposure and a ping each handled at rest;
- each cursor's shape as XFixes shows it, made again only when the X resources change;
- the maximize, the restore and the minimize asked of a window manager;
- the scale and the smallest size that the X resources' `Xft.dpi` gives.

The test `tsf`, on Windows, `cargo test -p uwui-windowing --test tsf -- --test-threads=1`, plays an
input method on the run's own thread, through Windows' text services, and a person's keys. It needs
a desktop whose foreground a new window takes, as CI's runner has: it types there. No input method of
Windows' is in use on it: it would take the test's keys. It checks:

- what is composed, its caret and its selection, accepted, and an emoji written alone, each edit whole;
  a word corrected away from the caret, a selection deleted; an edit that no message brings;
- the keys that the method takes and those that it leaves, all pressed at once, written in their
  order; the host turning while the method reads the messages itself, and the run ended there by the
  host, its panic or an installer; a method that moves its caret back each time, or edits as it is told;
- what the program writes beside a composition, which goes on; a composition kept as the window, or
  another program, takes the keyboard, as a field starts or stops, in a secret, which has no method,
  and at the run's end; the method back after another program, or once the text services gave their
  focus elsewhere;
- the place told to the method, as the box or the window moves; a thread that the text services
  refuse, whose keys come as they are.

The test `x11_clipboard`, run the same way on such a server, plays the other program of the clipboard:

- each form of a copy asked by the conventions, several at once, by an old program, too early, or of
  no text;
- a text longer than the server's largest request given and read, one past 16 MiB, and the program's
  own, the host turning meanwhile;
- a copy after a button alone, a request from between two copies, a seventeenth reader refused, one
  that asks again;
- the texts of programs of every kind, in UTF-8, in Latin-1, under one name alone, or none;
- a program that ends, leaves midway or says nothing, and a read too many;
- a copy replaced by another program's, an older copy refused, readers that leave, another program
  that names the host's window as the owner;
- the run's end without a clipboard manager, with a reader in the middle of a text, with a manager,
  with one that says nothing, and once the copy was replaced.

## Depends on

`slime-input`, the input's vocabulary; `uwui-time`, the times; `raw-window-handle`, the window's
pointers given to the host; `ctrlc`, the termination signals; `tracing`. On Linux,
`wayland-client` on libwayland's display, loaded at run time, `wayland-protocols`' xdg-shell,
xdg-decoration, the cursor's shapes, the fractional scale, the viewporter and activation;
`xkbcommon-dl`, libxkbcommon and libxkbcommon-x11 loaded at run time; `x11rb` on libxcb loaded
at run time, with XInput2, RandR, Present, XKB, the X resources and its loader of themed cursors,
which brings `xcursor`; and `rustix`, the loop's poll, eventfd and timerfd, the clocks, the
keymap's read and the machine's name. On Windows, `windows-sys`: Win32's window, messages and
waits, each display's scale, the mouse, touch and the pen's pointer messages, the keyboard and its
layouts, DWM's period, the display driver's vertical blank and the clock; the cloak's events and
`DWMWA_CLOAKED`, the session's lock, the display's state and the suspend's and resume's notices,
and the reason that the session's end shows; other programs' window events, the windows' order,
rectangles, styles, regions and frames, which tell a window covered; the frame's metrics, DWM's
visible border and the shell's auto-hidden taskbars, around the host's bar. On macOS, `objc2`,
`objc2-app-kit`, `objc2-foundation`, `objc2-core-foundation` and `objc2-quartz-core`: AppKit's
application, window, view and events, the run loop, the display's link and Metal's layer; and `libc`,
the clocks.

## Must not

- Depend on `uwui`, `uwui-render`, wgpu or its GPU's libraries, nor on an engine crate but
  `slime-input`, nor be depended on by a crate but `uwui-desktop`: `scripts/check.sh` checks all
  three.
- Show a type of a platform's library in its API.
- Run, poll or wake while nothing happens.
- Use `unsafe` but where it calls libxkbcommon and libxkbcommon-x11, and Win32, and where
  Windows' layer lends the host to its windows' procedures and shares the run's and each window's
  state with them, and where macOS's calls AppKit, answers it and lends the host to its run loop,
  each with its `// SAFETY:`; libxcb is reached through `x11rb`'s safe interface.
