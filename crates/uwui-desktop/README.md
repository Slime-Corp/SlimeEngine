# uwui-desktop

uwui's desktop host: an application on uwui alone, in windows of its own, their frames drawn on the
platform's signal and none at rest
([ADR-0270](../../docs/adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md),
[ADR-0271](../../docs/adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md)).
It speaks each platform itself, not through winit, through its platform layer, `uwui-windowing`:
Wayland, X11, Windows and macOS.
It leaves with uwui at M6d.11, under the same name and MIT OR Apache-2.0
([ADR-0407](../../docs/adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md)).

## Role

- Gives an application one call, `run(look, window, app)`, which never returns
  ([ADR-0226](../../docs/adr/0226-an-application-started-in-one-call-each-root-given-its-look.md)):
  the look first, its fonts, style sheets and themes; the first window's settings; the
  application, an `App`, whose `start` builds its roots and may fail, whose `step` runs after the
  events and before the frames, whose `close_requested` keeps a window, or the whole program, open
  or lets it close, whose `window_closed` tells it each window that closes during the run, before
  its roots go, and whose `stop` runs as the run ends, after a failure of the host too, so that it
  may keep its work; never after a panic, nor after a second termination signal, which ends the
  process at once. Each call takes the application's `Windows`: each window shows one target of
  the interface, the first `TargetId::MAIN`, each that `Windows::open` opens a new number, never
  used again; as a window closes while another stays, its target goes from the interface
  (`Ui::remove_target`). The run ends with its last window, unless the application stays open
  without one, on macOS alone (`App::stays_open`), which its icon in the Dock then opens again
  (`App::reopened`; [ADR-0361](../../docs/adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md)); a termination signal asks the
  application once, for every window
  ([ADR-0324](../../docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md)).
  On Windows and macOS, the session's end, a restart, a shutdown or a log-off, gives the
  application its `stop` with its windows still open, then ends the process, the application never
  dropped, the layer calling the host for it (`Handler::session_ends`); an installer's end of the
  program ends the run as a close allowed does ([ADR-0320](../../docs/adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md)).
- Stands on a platform layer, `uwui-windowing`, which runs the platform's loop and calls the host
  back at each turn, and knows neither the interface nor the GPU
  ([ADR-0279](../../docs/adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md),
  [ADR-0302](../../docs/adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md)).
  Wayland's window, X11's, Windows' and macOS's; its input, its times, its scale and its signal of frames are the
  layer's ([its README](../uwui-windowing/README.md)). A window whose image the platform lost, as
  X11 does with a covered one where no compositor keeps it, is drawn again.
- Holds a *core* that knows no platform, tested without a window on every platform:
  - `pacing`: nothing runs at rest; while frames run, one per refresh, each on the signal that the
    image before asked, drawn just in time where the layer tells when images show: it starts at the
    signal plus the period, less the frame's work from its turn's start and a margin that a frame
    drawn just in time widens when its image's signal says that it missed its refresh, or at once
    when that time has passed, as for the first frame after a rest
    ([ADR-0309](../../docs/adr/0309-input-to-shown-measured-beside-input-to-present-in-motion-an-input-reaches-the-next-image.md)); a window whose signal does
    not come holds its frames, an event of the window or a wake from another thread running one
    once the signal is late ([ADR-0187](../../docs/adr/0187-a-hidden-window-at-rest.md)); the time given to the
    interface predicted from the presentations that the layer tells (`FrameSource::Predicted`):
    the first refresh after the frame's usual work, on the grid of the last image shown and the
    period, plus the usual lag of recent frames that came as it does, in step with the signal or
    after a rest; where the layer tells none, on
    the grid of the signals (`FrameSource::OnGrid`), its period measured from their gaps
    ([ADR-0227](../../docs/adr/0227-the-time-that-motion-reads.md)).
    On Windows, where the signal comes whatever became of the image, frames start on it, unless
    `UWUI_JUST_IN_TIME`, set neither empty nor `0`, has them drawn just in time on the images' times
    that DXGI tells, a miss then judged by the refresh that showed the image
    ([ADR-0341](../../docs/adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)).
  - `statistics`: when Windows' images showed, from what DXGI tells of the swap chain: the present
    that each image was, and the time of the refresh that showed it. Read at each signal and as a
    frame starts, for the trace or for frames drawn just in time, and not at all otherwise.
  - `recovery`: the budgets within which it makes a lost device and a lost surface again, the
    engine's, adapted
    ([ADR-0264](../../docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md),
    [ADR-0305](../../docs/adr/0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md),
    [ADR-0409](../../docs/adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md)):
    a device replaced at once, or after waits that double where none opens, for about a minute; a
    surface given up made again after a wait or at once when its
    window changes, each window's surface within a budget of its own; past the budgets, the run
    ends.
  - `session`: the application's run, its interface and its windows, in the order of its calls:
    a close asked of a window or of the whole program, the windows that close while another stays
    told and their targets removed, the run's end with the last, or its going on without one on
    macOS, where the application stays open
    ([ADR-0361](../../docs/adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md)).
  - `crash`: what it keeps of the runs that did not end well, in the application's crash
    directory under the user's state directory
    ([ADR-0306](../../docs/adr/0306-uwuis-crash-reports-a-marker-held-by-a-lock-hours-counted-a-panic-ends-with-101.md)):
    a crash report written by its panic hook for a panic on the host's thread; a session's marker
    that each run holds by a file's lock and removes at its end, which the next start finds when
    the run did not end and tells; the hours of use, the runs and the crashes counted.
  - `agents`, with the feature `agents` alone: the program's channel for agents, the listener that
    `uwui-channel` gives, on uwui's families, the interface's and the declared actions'. It listens once the person turned it on,
    `UWUI_AGENTS=listen` as the program starts or `Windows::listen_for_agents`; takes the agents'
    requests within a budget of each turn; refuses their acts while the *prompt* asks the person
    whether an agent may drive the program, and their captures always; holds their waits until a
    frame meets them, their tool cancels them or their window closes; and gives the listener what the
    person decided at the prompt and at the *mark*, which names the agents attached on each window.
    The person's grants lie in `agent-grants.kdl`, beside the crash directory
    ([ADR-0321](../../docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
    [ADR-0336](../../docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)).
- A panic in any call of its layer to it, the application's code, uwui's or its own, and in
  `stop`, is caught before it leaves the call: the application is called no more and never
  dropped, the device and the windows still let go of, and the process ends with `EXIT_PANICKED`
  ([ADR-0298](../../docs/adr/0298-a-panic-ends-a-run-without-stop-the-same-rule-in-both-hosts.md)).
- `host`, at each turn of the layer: a closing asked of a window, or a termination signal, once
  for every window, given to the application; each window's size and scale given to its surface; a
  resume told to the program, logged and counted as asked from outside of every window
  ([ADR-0315](../../docs/adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md));
  the person's input given to the interface on its window's target, each window's pointers' moves
  gathered, each event's time the layer's; the agents' requests, with the feature `agents`; the
  application's step, once; the windows that it
  opened asked of the layer, those that close told to it and closed; the text that a window's outputs
  copy written on the clipboard, then each read that they ask passed to the layer, answered to the
  interface at a later turn, or at once with no text where the layer has no clipboard or sixteen wait
  ([ADR-0379](../../docs/adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md),
  [ADR-0384](../../docs/adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md)); each window's requests made;
  where the platform draws no bar, each window's frame told to the interface, which draws it, and
  what the frame asks served, a move, a resize, the window's menu, a maximize or a minimize on the
  layer, a close asked of the application as the platform's own would, the window's size the
  application reads its content's, below the bar ([ADR-0326](../../docs/adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md));
  on Windows, whose frame stays around the bar, what a point of the bar is answered to the layer
  from the interface's last layout (`Handler::point`), Windows moving and resizing the window by
  the bar's caption and top edge itself ([ADR-0334](../../docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)),
  and showing its Snap Layouts on the button of maximizing, uwui's buttons still
  ([ADR-0339](../../docs/adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md)); a
  lost device replaced and a surface given up made again, its window holding its frames meanwhile;
  each window's frame drawn when its pacing says so, its work counted from its own draw, the
  platform's signal asked just before its present, and an image drawn in part not presented, the
  frame drawn again after a wait that doubles, as is one that the GPU failed afterwards. The interface's
  list without the person's roots is drawn first, then theirs over it in a pass of its own, where one
  stands (`Ui::person_frame`).
- Opens its own device (`gpu`) on the first window's raw handles, which draws every window, each
  window a surface of its own on it: on the GPU that uses the least power, each refresh showing the last
  image presented before it (Mailbox, and DXGI's present that waits for no refresh), or each image in
  turn where the surface offers that alone (Fifo). It draws each frame's display list with
  `uwui-render` into the window's image. A lost device is replaced through the same instance of the
  graphics interface, every surface and every object of the old one gone first, each window's surface
  made again on the new one. Where none opens, as while a driver is updated, the windows stay open and
  draw nothing: one wake for each attempt, through an instance of its own, while the application, the
  person's input and the system's questions go on
  ([ADR-0409](../../docs/adr/0409-a-lost-device-that-does-not-come-back-at-once-is-waited-for-in-uwuis-desktop-host.md)).
  A window opened meanwhile is drawn with the others. A GPU on the processor never takes the place of a
  card.
  The device goes with the last window of an application that stays open; the next window opened makes
  another. `gpu` holds what is the same on every graphics interface, the rules of a window's surface
  among it (`gpu/upkeep`): when it is configured, made again or given up. One module below it calls the
  system's, chosen as the crate is built
  ([ADR-0400](../../docs/adr/0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md)); its
  rustdoc says what such a module gives:
  - `gpu/vulkan`, on Linux: Vulkan, from its version 1.1. Two frames at most are in flight, every
    window's together; each wait for the GPU has a limit, and nothing waits at rest.
    `UWUI_POWER_PREFERENCE=high` has the fastest GPU draw; one whose driver passed no version of
    Vulkan's conformance tests comes after all others but the processor. With the driver's
    `VK_EXT_swapchain_maintenance1`, an image drawn and not shown is given back; without it, the
    swap chain is made again. In a debug build, Vulkan's validation layer checks every call where it
    is installed: what it says goes to the program's log.
  - `gpu/direct3d`, on Windows, from Windows 10's version 1803: Direct3D 12, by DXGI, on a GPU of
    its feature level 11_0 at least. The program holds no compiler of shaders, which `uwui-render`
    holds compiled. Without such a GPU, Windows' own renderer on the processor, WARP, draws; it
    never takes the place of a GPU that was lost. Two frames, waits and `UWUI_POWER_PREFERENCE` are
    as on Linux. Each window has a swap chain of DXGI's flip model, whose images Windows shows
    without copying them, given a new size in place; while the window is larger than its last image,
    the window's color fills the rest, black on an older Windows (`docs/debt.md`), and nothing is
    stretched. No window is translucent: a swap chain made on a window refuses it. In a debug build,
    Direct3D's debug layer and DXGI's check every call where Windows has them, by its optional
    feature "Graphics Tools": what they say goes to the program's log.
  - `gpu/metal`, on macOS: Metal. Its images come from the layer that the window's view holds, which
    the platform layer makes; one is taken once the GPU has room for a frame, two at most in flight.
    Each wait has a limit but one, for Metal to schedule an image shown with the window's new size.
    `UWUI_POWER_PREFERENCE=high` has the fastest GPU draw: one that is not integrated, within the
    Mac rather than outside it unless the one outside drives the main display. Metal says that a
    frame failed once the GPU has ended it: the host hears it at its next turn. The device is lost
    where its GPU was unplugged or closed to the program; for any other reason, a memory too small
    among them, the frame alone is lost, and drawn again.
- Writes a trace of its windows' frames, of when each image showed, of the frames that missed
  their refresh, and of each input to present, each event naming its window's target, where
  `UWUI_TRACE` names a file
  (`trace`; its contract in `TRACE_ENV_VAR`'s rustdoc,
  [ADR-0307](../../docs/adr/0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md)),
  which `scripts/host-cost.py` reads.
- Gives each window's shape, which uwui's frame decides, to its platform layer before each image is
  drawn (`Layer::set_shape`), and draws the image at the size that the layer answers, the frame's
  margins included; the window's surface takes premultiplied alpha while the window shows what lies
  behind it, in its margins or rounded corners, opaque otherwise, through a lost device and a
  surface made again. It tells uwui that the frame is *solid*, without margins, shadow or rounded
  corners: on an adapter that draws on the processor, unless `UWUI_FRAME_SHADOW`, set neither empty
  nor `0`, forces the shadow, as the series does on lavapipe; where the surface offers no premultiplied alpha
  ([ADR-0328](../../docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md),
  [ADR-0332](../../docs/adr/0332-the-frames-shadow-forced-by-a-variable-of-the-environment-its-pixels-read-on-westons-screen.md)).
- Lets an input method write in the interface's fields, on Wayland and Windows (`text_input`): tells its
  platform layer the field that takes text, as uwui's outputs say, and gives the interface the
  method's edits
  ([ADR-0387](../../docs/adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md)).
- Gives screen readers each window's tree, always (`readers`): `uwui-accesskit` translates the target's
  meaning after a frame, once a reader asks, or when the title or the window's box changes; the window's
  node, which the host makes, holds both; the platform layer's adapter serves it. What a reader does is
  done after the turn's input, before the agents' requests. A window that holds its frames draws up to
  three for each ask from outside while it is read (`pacing`)
  ([ADR-0397](../../docs/adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md)).
- Holds its frames on Windows while other windows cover all of its window, as its platform layer
  tells it; `UWUI_COVERED_DRAWS`, set neither empty nor `0`, keeps such a window drawing
  ([ADR-0322](../../docs/adr/0322-a-windows-window-covered-by-others-chromiums-rule-borderless-displays-a-net-while-held.md)).

What waits for its milestone: on macOS, what its platform layer leaves to M6d.7d3
([`uwui-windowing`](../uwui-windowing/README.md)), and screen readers there.
With the feature `agents`, a capture asked by an agent is refused, and no tool starts an
application with a token of its own.
[`debt.md`](../../docs/debt.md) holds the rest.

## Entry points

- `run(look, window, app)`, its exit statuses `EXIT_HOST_FAILED`, `EXIT_START_FAILED`,
  `EXIT_PANICKED` and `EXIT_TERMINATED`; its rustdoc says where the crash directory lies and what
  it holds.
- `App`, `Asked`, `Close`; `Look`; `WindowSettings`, how a window opens and the application's
  version; `Windows`, the application's windows, which `open` opens; `Window`, a window's target,
  its state and the application's requests, `bring_to_front` and `request_attention` among them,
  and the doors of the tests `lose_device` and `lose_surface`.
- With the feature `agents`, off by default: `Windows::listen_for_agents`, which the application
  calls for a command of the person's, never by itself nor for an agent's press, and
  `Windows::listens_for_agents`.
- `examples/application.rs`: buttons, a field, a list and a dialog, at rest between inputs, which
  writes `resumed after <seconds> s` when the system resumes; `F11` fills the display and leaves
  it, `F8` and `F9` ask for the front and for attention five seconds later, so that another
  program can be brought forward first, each written as the window asks, with the window's size
  and state once `F11` was pressed; with `--commands`, the losses, a panic, a window kept open, an
  endless bar of progress (`spin`), each step made longer than a refresh (`slow`), another window
  opened (`window`) and a window closed
  (`close <n>`), its first window filling the display, maximized, minimized or brought back
  (`fill`, `unfill`, `maximize`, `restore`, `minimize`, `front`), the application staying open
  without a window (`stay`), an element's place by its path, the prompt's buttons among them
  (`where <path>`), a text copied or the clipboard read by the program (`copy <text>`,
  `copy lines <n>`, `paste`, `paste after <text>`, which copies it in the same step, `quit with
  <text>` and `closing with <text>`, which copy as it ends, or as it is asked to), and, on Windows,
  its window cloaked (`cloak`, `uncloak`) taken on its standard input. Built with the feature `agents`, its bar holds *Agents*, which has it listen for agents,
  or stop.
- `examples/blank.rs`: a *blank window*, the platform layer and `gpu` alone, whose files it takes from
  `src` as they are: it draws an empty list, a black window, and again at each input, and nothing at
  rest. It writes the same trace, with the host's `trace.rs`; with `--fullscreen`, it opens filling its
  display. `scripts/host-cost.py` measures it and `application` in one compositor: what `application`
  adds above it is the interface's and the application's own cost, its text and its shapes among it.

## Tests

`cargo test -p uwui-desktop` runs the core's tests, on every platform, without a window: among them, the
rules of a window's surface, on a stand-in for its chain, and those of a lost device, on an adapter that
comes back at the third attempt, or never; on Windows,
Direct3D 12's half too, on small windows that the tests open, drawn by the GPU, else by WARP: two frames
at most in flight, the person's list over the program's, an image given back, a window resized and the
color around its images, several
windows, a swap chain made again, a device lost and a GPU that never answers, any message of Direct3D's
debug layer or of DXGI's failing the test where they are installed; on Linux,
Vulkan's half too, on surfaces without a window (`VK_EXT_headless_surface`), each test with
`VK_EXT_swapchain_maintenance1` and without it: two frames at most in flight, the person's list over the
program's, an image given back, a
window resized, made translucent and closed while its frames are drawn, several windows, a surface and a
device lost; then, on functions that stand in for the driver's (`gpu/vulkan/tests/stand_in.rs`), X11's
window that has a size of its own, a present refused, a GPU that never answers, a driver that tells no
present's end, and a lost device replaced, by the processor only where the processor drew; on macOS,
Metal's half, on layers without a window: the like, images shown within Core
Animation's transactions too, a GPU that is late, and one that fails frames, as an object says that stands
in for their commands; with `--features agents`, its channel's too, a tool of the test's own attached,
driving, waiting and refused. `VK_ADD_LAYER_PATH="$SLIME_VULKAN_LAYERS"` puts Vulkan's validation layer under
these tests and those below: a message from it fails the test. The `rest` tests, `test = false`, run the
example on the display that the environment names, the Wayland compositor of `WAYLAND_DISPLAY`, else the
X server of `DISPLAY`. The first:
an image presented, in its trace too with when it showed, and at rest after its start; where the compositor takes input,
the pointer put on its button *Add*, whose hover draws frames, an input to present in its trace,
and at rest again; its field clicked, `s` and `a`
typed, and the row that *Add* makes named `sa`, at rest again; then ended by SIGTERM through its
closing. The second: its device lost
on purpose, then its surface, each followed by a new swap chain's image, then at rest; two devices
more replaced, and the fourth ending the run with `EXIT_HOST_FAILED`, the application stopped. One
more gives the first of two windows' surface up, then loses the device before that surface is made
again: both windows are drawn again. Two
more have the first attempts to replace the device fail: at rest between two attempts, answering, a
window closed and another opened meanwhile, then drawn again; and closed when asked, no device ever
back. The
third: the window drawn at the scale that the compositor prefers, and the start's token of
activation passed on. The fourth: a panic in its step ending the run with `EXIT_PANICKED`, neither
`stop` called nor the application dropped, its crash report written and its marker left; the next
start finding that marker, then killed; the start after finding the killed run's, ending cleanly,
and the tally counting three runs and two crashes. The fifth: a window kept open when asked to
close, ended by a second termination signal with `EXIT_TERMINATED`. Two more open several
windows: a second window, both drawing their first image and at rest; the first closed while the
second goes on and settles; a third opened; a termination signal asked once for both, the run
ending; and the only window closed by the application, the run ending with status 0. One more,
where uwui draws the bar and the compositor takes input: the window moved by its caption, resized
by its corner from its frame's margin, a click beyond the edges' reach passing through, maximized
without margins, restored and minimized by its buttons, then a second run closed by its button,
ending with status 0; where uwui draws the bar, the first test's points lie below it. One more
where uwui draws the frame: the window's geometry, input and opaque regions and alpha read in its
protocol. This one, the bar's and the scale's force the frame's shadow on lavapipe
(`UWUI_FRAME_SHADOW=1`). One
more, built with the feature `agents`, where the compositor takes input: *Agents* clicked, a tool
that attaches, *Act* then *Allow this time* clicked in the prompt, the tool then pressing *Agents*
without effect, finding and pressing *Add*, a capture refused, at rest with the mark shown, and the
mark's *Detach* clicked, which ends the
tool's connection. One more, where the display takes input, on the clipboard: a text
copied by the keys in a field and pasted by them, a long one copied by one program and read by
another, a copy replaced, a program stopped while others read it, and what is left of a copy once its
program ended. Three more on what Linux' half does with Vulkan: the second's losses coming while the
window changes its size, one at a time and together; the window moved to an
output of scale 2 and back to one of 1, whose scale then becomes 1.5, drawn at each, in a Yuna whose
outputs `UWUI_TEST_SETS_SCALE=1` lets the test change; and the validation layer found listening to the
example, where `VK_ADD_LAYER_PATH` names its folder. The last:
the blank window's first image in its trace, then its end on SIGTERM with status 0. Those runs reach no
session bus. `scripts/screen-reader-check.sh application` gives the example one of its own, with AT-SPI,
and reads and uses it as a screen reader does; its header says what it holds. Each run has a
state directory of its own, never the user's. `scripts/check.sh windowed` runs them in a headless
Yuna, whose seat's virtual pointer and keyboard click and type as a person, and
`scripts/compositors.sh` the first three, the losses' during a resize, the two of several windows and the
clipboard's in Yuna, sway, KWin and Mutter, the third on an output at 1.5; the bar's and the frame's in all four too,
which run where uwui draws them, under Mutter alone (ADR-0326, ADR-0337); and the first two, the losses'
during a resize, the two of several windows and the clipboard's under Xvfb, where the window's images' presentations are not told
([`compositors.md`](../../docs/compositors.md)). `scripts/check.sh lint` checks that its tree
holds no engine crate but `slime-color` and `slime-input`, that no other crate of the workspace depends
on it, that `uwui` pulls no windowing library nor the GPU's, and that its platform layer pulls neither
`uwui`, `uwui-render` nor the GPU's, and serves no other crate.

On Windows, the `windows` test, `test = false`, runs the examples on the desktop of the session,
the examples built first, one test at a time: the application at rest after its
start, by each thread's cycles on the processor, every thread named where one runs or ends, with
the module where it started, a watch where only workers of Windows' thread pool ended made again
([ADR-0329](../../docs/adr/0329-the-hosts-windows-job-made-reliable-a-pools-release-watched-again-turns-within-a-drag-yield-to-input.md)); its
title; the mouse moved onto *Add* through `SendInput`, its hover drawn, the arrow shown, an input to
present in its trace, at rest again, the I-beam over its field; its right border dragged, frames
drawn while the button is held, from within Win32's modal loop of the resize, down to its smallest
size and no smaller; Ctrl+Break during such a drag ending the run, the button still held; closed
by `WM_CLOSE`, as the close button asks, and by Ctrl+Break, each through its closing; its device
then its surface lost, each drawn again, then at rest; the same losses while the window changes its
size; a device back at the fourth attempt, the example answering meanwhile; two windows at rest, the first closed, a
command and Ctrl+Break still reaching the program; the second dragged by its title, each step
made longer than a refresh, both drawing
while the button is held still, then closed within its drag, the first drawing on; both held under
a window of the test's own, the first under the second, the second while minimized
([ADR-0325](../../docs/adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md)); the blank window's first frame in its trace,
then its end with status 0 when asked to close; the blank window opened with `--fullscreen`,
covering its display without a frame; the field clicked, the window waited for until it holds
the foreground, the keys `s` and `a` sent by scan codes, each let go however the test ends, and
the row `sa` that *Add* makes found; a text copied by Ctrl+C to a program of the test's own, and
pasted by Ctrl+V from it, the clipboard held open meanwhile, a promised text given late;
*Add* tapped through Windows' touch injection, where the
runner allows it, its one row found and no second one, and where it does not, `touch: not run`
and the error written, or a failure where `UWUI_TEST_EXPECTS_TOUCH=1` asks for touch, as on CI's
runner, a test run last, apart from the others, as Windows' touch keyboard, started after a first touch, asks
the foreground window through UI Automation; F11 pressed by its scan code, the window covering its display without a frame, then
pressed again, the window back framed at its place and size; the example's endless bar of progress
drawing, its frames stopped while its session is told locked and while it cloaks its own window,
and drawn again after each; the same bar under a window of the test's own, opaque and topmost,
its frames stopped while the window covers all of it, drawn while a strip of it shows, while the
window is translucent, hidden or closed, stopped again as it is shown, drawn while Alt+Tab's view,
held open, previews it, open before the bar starts or after, and stopped as the view goes; a suspend and a resume posted a second and a half apart, `resumed after
1 s` written; the session's end, `WM_QUERYENDSESSION` answered yes and `WM_ENDSESSION`, `stopped`
alone written and the process ended with status 0; the same end as an installer's Restart Manager
tells it, `stopped` then `dropped`, with status 0; uwui's bar within Windows' frame, the client's
top at the window's, Windows' hit test read at its border, the bar's top edge, corner and caption
and the content, three buttons found along the bar, a double click on the caption maximizing the
window over its display's work area and restoring it, a secondary click showing the system menu,
the buttons maximizing, restoring and minimizing it, a drag of the caption moving it and its
button of closing ending the example; with the feature `agents`, *Agents*, then *Act* and *Allow
this time* in the prompt clicked for a tool that attaches, and the mark's *Detach*, as `rest` does;
the blank window keeping Windows' caption; the images' times read from DXGI while the bar of
progress draws, across a surface made again, where it gives them, and where it does not,
`the images' times: not told by DXGI` written, or a failure where `UWUI_TEST_EXPECTS_SHOWN` asks for
them, as on CI's `windows-2022`; the bar's buttons, which answer Windows' codes, lit as the pointer
comes and put out as it goes to the caption or the content, a press dragged off one and a secondary
click acting not, Windows' Snap Layouts shown below the button of maximizing, gone as the pointer
leaves, a click with them open maximizing still, where the shell shows them, and where it does not,
`snap layouts: not shown` written, or a failure where `UWUI_TEST_EXPECTS_SNAP_LAYOUTS` asks for
them, as on CI's runner; the button of maximizing tapped by an injected finger, which acts once and
not when it lifts elsewhere, nor when it comes from the caption, whose drag brings the window, and
which lifts still once F11 took the bar away, then hovered and tapped by an injected pen, which also closes the
window, in a test run beside *Add*'s tap
([ADR-0339](../../docs/adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md),
[ADR-0334](../../docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md)). After the resize, the mouse moved off the border onto the
content finds the window's own arrow again. The resize needs Windows to show a window's content
while it is dragged: the test turns that setting on for the session where
`UWUI_TEST_SETS_DRAG_FULL_WINDOWS=1` asks, as on CI's throwaway runner, and fails elsewhere where it
is off. Another test sets the display to 1920 × 1080 and changes its scale, by one
step and two, there and back three times, where
`UWUI_TEST_SETS_SCALE=1` asks, as there too, and finds the window's size in logical pixels kept;
elsewhere it writes that it did not. Another gives the session Microsoft's Japanese input method,
where `UWUI_TEST_SETS_INPUT_METHOD=1` asks, as there too, and gives the one before back, the Japanese
one left among the person's: what is
composed, converted and accepted in the example's fields, kept in a field left for another, typed as
plain keys in a secret, and closed in the middle of a composition
([ADR-0389](../../docs/adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md)).
Each run keeps its state in a directory of its own, which `LOCALAPPDATA` names, and fails on any
message of Direct3D's debug layer or DXGI's where they are installed. CI's
`windows (host)` job runs it on its runner's desktop; `scripts/check.sh lint` lints it for
Windows.

On macOS, the `macos` test, `test = false`, runs the `application` example, built first, one test at
a time, opened as a person opens an application, in a bundle of its own by the system's `open`: at
rest after its start, by each thread's time on the processor; the mouse posted onto *Add*, its hover
drawn, at rest again; the wheel over its list; closed by its window's button; its bar of progress
at the display's rate, and while its border is dragged, held still and dragged past its smallest
width, the display captured meanwhile; its buttons that zoom it, minimize it and fill the display,
then the same asked by the application, its image whole in captures of the display, the last asked
held, from the Dock too; a window closed in full screen and on its way there; a second window closed while
its title is dragged; a second and a third placed below and right of the one in use, one closed, the
others drawing on; the application staying open without a window, at rest, then opened again as the
Dock does; ⌘M, ⌃⌘F, ⌘H, ⌘W and ⌘Q through its menu bar; the cursor over a field and over a button;
a trackpad's scroll and its momentum, then at rest; SIGTERM within a drag of the border or the title,
the button held; SIGTERM without a bundle, with status 0; the Dock's Quit, allowed, and refused
twice by an application that keeps its window; the session's end; a panic in the application's step;
its device then its surface lost, at rest and as its border is dragged; windows opened, resized and closed
sixteen times, none of their images left in its memory; with the feature `agents`, a tool allowed by clicks
on *Agents* and the prompt, then detached ([ADR-0342](../../docs/adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md),
[ADR-0361](../../docs/adr/0361-an-application-without-a-window-on-macos-alone-its-usual-menus-the-systems-full-screen.md)).
CI's `macos` job runs it; `scripts/check.sh lint` lints it for macOS.
Metal checks every call of Metal's half where `MTL_DEBUG_LAYER=1` is set, and stops the program at a wrong
one: the unit tests, and this test's example, which is given each `MTL_…` variable. CI runs the first and
the two tests of losses so.

## Dependencies

`uwui`, the interface it hosts; `uwui-windowing`, the platform layer below it; `uwui-render`, which
draws it, with its feature `vulkan` alone on Linux, `d3d12` alone on Windows, `metal` alone on macOS; on
Linux, `ash`, Vulkan's functions, whose library it opens as it runs; on Windows, `windows`, Direct3D
12's interfaces and DXGI's; on macOS, `objc2`'s bindings to Metal, to the layer that holds a window's
images, and to AppKit's view, asked for that layer; `raw-window-handle`, the window's pointers from which
its surface is made;
`slime-input`, what an input method composes; `tracing`; with the feature
`agents`, `uwui-agent`, the messages of uwui's core for agents, and `uwui-channel`, which carries
them; for its tests, on Windows,
`windows-sys`, through which its Windows test reads the example's threads, finds its window,
moves the mouse, sends keys, injects touch and the pen and sends the session's notices, and the `application`
example cloaks its own window; and on macOS, `libc` and bindings to Apple's frameworks, `objc2`'s,
through which its macOS test does the like: the threads, the window's place, the
mouse, the keys and the trackpad posted, the cursor and the display read, the quit.

## Must not

These rules bind its library. Its Windows test calls Win32, through `windows-sys`, and its macOS
test Apple's frameworks, through `objc2`'s bindings.

- Depend on an engine crate besides `slime-color` and `slime-input`, which leave with uwui, nor be
  depended on by one; `scripts/check.sh` checks both.
- Speak a platform itself: its layer does, below it. `scripts/check.sh` checks that it names none
  of the platforms' libraries but `windows`, and none of its features but the GPU's, and the bindings that
  `gpu/metal` alone calls. Of AppKit, that module asks the view for its Metal layer, and whether some of
  its window shows: nothing else.
- Show a type of a platform's library in its public API.
- Run, poll or draw while nothing happens.
- Reach the GPU by another library than the system's own interface, which `scripts/check.sh` checks of
  every crate of uwui's; nor have `gpu/mod.rs` know that interface, which the modules below it call.
- Use `unsafe` but where it calls Vulkan, in `gpu/vulkan`, or Direct3D 12 and DXGI, in `gpu/direct3d`,
  lends Metal's objects to the renderer, in `gpu/metal`, or keeps the window's raw handles live for the
  surface made on them, each with its `// SAFETY:`.
