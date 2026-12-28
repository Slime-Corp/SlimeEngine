# 0318. Windows' keys from their messages, AltGr neither Control nor Alt, touch and the pen through pointer messages

- Status: Accepted; decided by an agent in the owner's absence, on the owner's delegation of
  2026-12-12; approved by the owner on 2026-12-12; superseded in part by
  [0325](0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md) (Space's text after a dead key)
  and by [0339](0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md)
  (the pointer messages outside the client area)
- Date: 2026-12-12

## Context

M6d.7c2, "Windows' keyboard, focus and touch"
([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7c2--windows-keyboard-focus-and-touch)), gives `uwui-windowing`'s
Win32 layer the keys, the person's layout, dead keys, AltGr, the modifiers and both Shift keys,
the focus, and touch and the pen through Windows' pointer messages
([ADR-0317](0317-m6d7c-cut-in-three-windows-on-windows-sys-its-frames-on-the-displays-vertical-blank-direct3d-12-by-default.md)).

The facts, read in the repository and in Microsoft's current documentation, and in winit's, SDL's
and GLFW's sources, on 2026-12-12:

- `slime_input::KeyEvent` gives Windows' column already: after a dead key that does not combine,
  a character key's press is the plain character and its text both characters (`"^q"`), as
  Windows' `WM_CHAR` gives them; named keys give the same text on every platform. `Modifiers`
  promises that AltGr counts as neither Control nor Alt. `uwui`'s field types where Control and
  Alt are both held or both not (`Platform::types`); its shortcuts compare them exactly.
- Win32 tells a key by `WM_KEYDOWN`, `WM_KEYUP` and their `WM_SYS*` forms, with the scan code, an
  extended bit, a repeat count and the key's previous state in `lParam`. `TranslateMessage` puts
  the text before the next message as `WM_CHAR`, or `WM_DEADCHAR` for a dead key; a dead key that
  does not combine gives two `WM_CHAR`. Windows repeats every key held, modifiers included. Its
  virtual keys name no side of Shift, Control or Alt; the scan codes do, but some keys come with
  none (media keys, the clipboard's history, `SendInput` by virtual key) or a shared one (Pause and
  Num Lock). AltGr comes as a left Control without the extended bit, then a right Alt with it,
  pressed and let go together; SDL and GLFW tell them apart by the same message time. With both
  Shift keys held, Windows tells one release. Print Screen and Korean's two language keys come as
  a release alone. Some key-ups never reach the window: after a hotkey such as Win+V, inside a
  menu's loop, or while the window is not focused; `GetKeyState` follows the keys as the thread
  reads its messages.
- `ToUnicodeEx` translates a key in a layout without a message; it changes the system's dead-key
  state, which the whole desktop shares, unless its flag 4 is given, which Windows 10 1607 and
  later honour. winit and SDL build a table per layout with it; Chromium passes the flag.
  `uwui-windowing` needs Windows 10 already.
- Alt alone and F10 open the window's system menu through `DefWindowProcW` (`SC_KEYMENU`), and Alt
  with a letter beeps; `DefWindowProcW` also makes `WM_APPCOMMAND` of the media keys and opens the
  system menu on Alt+Space. uwui's bar of menus opens when Alt is let go alone (`uwui`'s
  `key_input`), and uwui accepts Space as a press of the focused button.
- Touch and the pen come as `WM_POINTER*` messages from Windows 8. A window that answers them for
  a pointer gets no mouse message made from it; one that leaves them to `DefWindowProcW` gets
  mouse messages, the pen's after the gesture engine's delays and its press-and-hold right click.
  Microsoft promises no pairing of their downs and ups or enters and leaves, and says that a
  pointer whose capture changed usually tells nothing more. `GetPointerInfo` gives each point's
  `PerformanceCount`, the counter of the host's clock, at the message's reception or the
  digitizer's scan.
- [ADR-0302](0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md)
  built a stylus's shape in `uwui` and left the stylus to uwui's first stage: nothing reads its
  pressure before it. On Wayland and X11 a pen reaches an application as the mouse.
- The Linux layers repeat no modifier, tell no release for a key still held when the focus goes,
  nor a press for one already held when it comes; they tell the modifiers released.
- A window that fills its display keeps the place it had before in physical pixels: after a change
  of scale it comes back at another logical size (`docs/debt.md`).

## Decision

**A key is told from its message, its text from `TranslateMessage`'s.** The layer reads
`WM_KEYDOWN`, `WM_KEYUP`, `WM_SYSKEYDOWN` and `WM_SYSKEYUP`, and the character messages that
follow a press, `WM_CHAR`, `WM_SYSCHAR`, `WM_DEADCHAR` and `WM_SYSDEADCHAR`, their UTF-16 joined,
which give the press its text. It tells each, then hands each to `DefWindowProcW`, whose own
meanings stay but where this ADR says otherwise below. The translation is a pure function of the
messages and a table of the layout, compiled and tested on every platform; only its calls of Win32
are Windows'.

- `physical` is the scan code, its high bit cleared, `0xE000` added where extended; a scan code of
  0 is read from the virtual key (`MapVirtualKeyExW`, `MAPVK_VK_TO_VSC_EX`); Pause, Num Lock,
  Print Screen, the right Shift under an input method, and Korean's language keys by a table of
  exceptions, each with its test; `VK_PACKET`'s key is `Unidentified`.
- `logical` comes from the layout's table, built with `ToUnicodeEx` and its flag 4, which changes
  nothing of the system's state, once per layout and again at `WM_INPUTLANGCHANGE`: a character
  as Shift, AltGr and Caps Lock make it, never Control; a dead key as `Key::Dead` with its
  character; a named key by its virtual key, Pause's, Num Lock's and Scroll Lock's by their place,
  which Control does not change; the space bar is `Space` where its level types a space or
  nothing, and a character key where it types another, as Linux's keymaps make it. A press after a dead key takes the composed character, or,
  when the two do not combine, the plain one.
- The text is `TranslateMessage`'s, with three rules. A named key's text is the one `KeyEvent`
  gives, whatever the character messages say; Space after a dead key gives the dead key's
  character. Where Control is held without Alt, the character messages give control codes, and
  the text is the table's character without Control. Text that follows no press, as Alt with the
  numeric pad's digits or an input method's, is told as the press of an `Unidentified` key with
  that text, then its release.
- A press is a repeat where `lParam` says the key was down before; a Shift, Control or Alt key,
  whose virtual key names no side, only where the layer holds that same side, if it holds the
  other: Windows marks one side's press as a repeat while the other side is down. A repeat count above one is told as that many repeats. Windows'
  repeats of Shift, Control, Alt, AltGr, the Windows keys and the lock keys are not told: Linux's
  keymaps repeat none of them.
- A release of Print Screen or of Korean's language keys, which Windows tells by their release
  alone, is told as the key's press then its release, at the release's time. Another key's release
  that the layer does not hold, whose press went to Win32's modal loop or came before the focus,
  is told as a release alone, as on Linux; a modifier's, as Alt's after Alt+Tab into the window, is
  not told: the modifiers tell its state, and a press of Alt then its release would open uwui's bar
  of menus.

**The modifiers are Windows' own state of the keys.** The layer reads them with `GetKeyState` of
each side's key, at each key message, at `WM_SETFOCUS`, and at the end of Win32's modal loops, and
tells them once per change, before the key they change. At each turn, a Shift or Windows key that
the layer holds and `GetKeyState` finds up is told released. The keys held are forgotten at a loss
of the focus and at the end of a modal loop.

**AltGr is neither Control nor Alt.** The left Control that Windows sends with a right Alt, at the
same message time, is not told, at the press nor at the release: SDL's and GLFW's rule, which
Microsoft documents the sequence of but not the time. The right Alt is `NamedKey::AltGraph` where
the layout has AltGr, a layout that the table finds to give other characters with Control and
Alt; its modifiers then hold neither Control nor Alt, as `Modifiers` promises. A shortcut of a
plain letter still fires on AltGr with that key where AltGr types a character that is not ASCII,
as uwui reads such a key by its place: on every platform.

**Both Shift keys are told apart.** Each has its place, `ShiftLeft` or `ShiftRight`. Windows'
release of both releases both held; the first let go is told late, unless a turn's reading of
`GetKeyState` tells it sooner (`docs/debt.md`).

**The application keeps Alt and F10.** `SC_KEYMENU` is answered without Windows' menu but for
Alt+Space: Alt alone and F10 reach the program and open nothing, and Alt with a letter does not
beep. Alt+F4, Alt+Space, Shift+F10's context menu and the media keys keep Windows' meaning; the
key that completes Alt+Space or Alt+F4 is not told, so that Space presses no button as the
system's menu opens, nor Alt's release then, which would read as Alt alone where the program keeps
its window.

**The focus is told as the window gains or loses the keyboard,** `WM_SETFOCUS` and `WM_KILLFOCUS`,
stamped as received: `Focus(true)` then the modifiers held, `Focus(false)` then the modifiers
released. The layer forgets a dead key of its own; the system's, which the whole desktop shares,
stays, and a press's `logical` follows the character message it gets. No key held across the
change is told at the change, as on Linux: a key held as the focus comes is told by its release
alone.

**Touch and the pen come through pointer messages.** The layer answers `WM_POINTERDOWN`,
`WM_POINTERUPDATE`, `WM_POINTERUP`, `WM_POINTERENTER`, `WM_POINTERLEAVE` and
`WM_POINTERCAPTURECHANGED` of touch and the pen, so that Windows makes no mouse message of them; a
mouse message that Windows still marks as made from them is dropped, as a guard. `WM_NCPOINTER*`,
`WM_POINTERACTIVATE` and a touchpad's pointer stay Windows'. Each point is told at its
`PerformanceCount`, on the host's clock; the points that Windows coalesced into one message are not
read, as the mouse's are not (`docs/debt.md`).

- A finger goes through the core's `Fingers`, as on Wayland and X11; `Fingers` gains a cancel of
  one finger. A finger whose capture changed, or whose point Windows flags cancelled, leaves
  without lifting, stamped as received; touch's enters and leaves tell nothing.
- The pen is the mouse, as on Wayland and X11: its contact presses the mouse's primary button, its
  hover moves it, and its leave, its capture changed or its cancel leave it. Its pressure and tilt
  wait for uwui's first stage, as ADR-0302 left the stylus.

**Leaving the display, the window comes back at its logical size,** at its place, at the scale of
the display that then holds it.

**Tests.** The translation's unit tests run on every platform: dead keys and the named keys after
them, AltGr's press and release with its Control dropped, both Shift keys, repeats and the
modifiers' dropped, the scan codes' exceptions, `VK_PACKET`'s surrogates, a release alone, the
focus. The pointers' tests run on Windows, as does a unit test that loads the French and German
layouts, without making either the person's, and builds their tables. The CI test of the card
types into the example by scan codes, once the example's window holds the foreground, and lets
every key go however it ends; another presses F11 twice, the window filling its display then back
at its place and size; a test touches *Add* through Windows' touch injection, finding one row
alone, and says so where the runner refuses it, but on CI's runner, where it fails.

## Alternatives considered

On the text:

- **`ToUnicodeEx` alone, at each press, without `TranslateMessage`:** one source, but it consumes
  the dead key that the system holds unless flag 4 is given, and gives nothing of the input
  methods that M6d.8 reads through `TranslateMessage`.
- **A table without flag 4,** as winit and SDL: races with the system's dead keys while it is
  built; Windows 10 1607 and later honour the flag, and the layer needs Windows 10.

On the modifiers:

- **A record of the keys held, kept by the layer alone:** no call, but key-ups that never reach
  the window leave a key held, and a held Alt or Windows key stops the field's typing and pasting.

On AltGr:

- **Control and Alt together,** as Chromium and Firefox: Windows' own state, and what `uwui`'s
  field accepts, but against `Modifiers`' promise, and a shortcut Ctrl+Alt+X then fires on AltGr+X.

On the system's keys:

- **Every key message answered, `DefWindowProcW` never called,** as SDL: Alt and F10 kept the
  simplest way, but the media keys' `WM_APPCOMMAND` and Alt+Space lost.
- **Alt and F10 left to Windows:** no code, but uwui's bar of menus never sees Alt alone, and a tap
  of Alt takes the keyboard into a menu the person did not ask for.

On the focus:

- **Releases told for the keys held,** as winit: a game sees each press paired; but the Linux
  layers do not, and uwui leaves the pairing to the program.

On the pen:

- **The pen left to Windows' mouse messages:** no code, but a tap's click comes at the lift, a press
  held becomes a right click, and the pen's times are lost.
- **The pen as a stylus, with its pressure and tilt:** what Windows gives with the place; but read
  by nothing before uwui's first stage, a name and an end of its own to keep for a pointer that
  Windows pairs nowhere, and against ADR-0302's choice for every platform.
- **The pen as a finger:** the touch's code alone; but the pen's hover lost, and a pen that a
  desktop's programs treat as a mouse made to scroll where it drags.

## Consequences

- `uwui-windowing` gains `windows-sys`'s pointer feature, and `uwui-desktop`'s Windows test the
  touch injection's; no crate joins the lockfile.
- uwui's bar of menus answers Alt alone on Windows as on Linux; Windows' system menu opens by
  Alt+Space, the window's icon and a right click on its title.
- `uwui`'s comments that read AltGr on Windows as Control and Alt (`shortcuts.rs`, `field.rs` and
  its test) are corrected; `Platform::types` still accepts both forms.
- A pen reaches an application as the mouse on every platform, until uwui's first stage.
- CI checks the translation on every platform, the layouts' tables on Windows, the typing in the
  example on the runner, and touch where the runner allows its injection. What it cannot run is
  checked by hand: the person's own layouts, a pen, a touch screen, the media keys.

## Validation and reconsideration

Read: Microsoft's documentation of the keyboard's messages, `ToUnicodeEx`, `MapVirtualKeyExW`,
`GetKeyState`, `WM_INPUTLANGCHANGE`, `WM_APPCOMMAND`, the pointer messages and functions,
`SendInput` and touch injection; winit's, SDL's and GLFW's current sources; uwui's and the
engine's promises. An attack on the first draft, by a fresh agent, found Windows' repeats of the
modifiers, key-ups that never come, Alt+Space's Space, the scan codes' exceptions, the keys told
by their release alone, text without a press, and tests that could not fail; each is answered
above. Assumed until CI checks it: that the runner's session gives the example the foreground and
takes `SendInput`'s keys. A layout whose table `ToUnicodeEx` gives wrongly, or an input method that
`TranslateMessage`'s text breaks, would justify reading the text from `ToUnicodeEx` alone.
