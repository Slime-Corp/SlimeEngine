# Keys, touch and the mouse on Windows

Concerns: `crates/uwui-windowing/src/win32_keys.rs`, `crates/uwui-windowing/src/windows`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How the messages of Windows become the [input](input.md) that uwui's desktop host is given. It is the crate `uwui-windowing`, called
the *layer*: `win32_keys` for the keys, `windows::touch` and `windows::pointer` for the rest. What a field takes from an input
method has [its own page](input-methods.md); so have the buttons of [uwui's bar](windows-bar.md).

## A key and its text

- **A key is told from its message, its text from what Windows typed:** the character messages that follow a press, which
  `TranslateMessage` makes. The message then goes on to Windows' own handling (`DefWindowProcW`), whose meanings stay but where this
  page says otherwise.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **`ToUnicodeEx` serves one thing: the table of the person's layout,** read once and again as the layout changes. It is always called
  with the flag that changes nothing of the system's state, whose dead key it would else spend.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **The translation is a pure function** of the messages, of Windows' state of the keys and of that table. It knows Win32 by its
  numbers alone, so that every platform compiles and tests it. Each exception among the scan codes, a key's numbers by its place, has
  its test.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **What a key means follows Shift, AltGr and Caps Lock, never Control.** With Control held without Alt, Windows types control codes:
  the text is then the table's character without Control.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **The layer keeps no dead key of its own.** Space's text is the characters that Windows gives it, a dead key's after one, else a
  space: right even where the dead key was typed in another window, or spent by another program.
  ([ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **Text that follows no press,** as that of Alt with the numeric pad's digits, is told as the press of an `Unidentified` key with that
  text, then its release.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))

## Presses and releases

- **One keyboard serves every window of the program,** each event told to the one that holds the focus.
  ([ADR-0325](../../adr/0325-several-windows-on-windows-the-runs-state-apart-a-window-of-messages-a-signal-per-display.md))
- **The repeats of a modifier or of a lock key are not told,** as on Linux. A message that counts several presses is told as that many
  repeats.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **The keys held are forgotten** as the focus goes, and at the end of a loop of Windows' own, a move, a resize or a menu, which takes
  the keys meanwhile.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **A release whose press the layer does not hold is told alone,** as on Linux. A modifier's is not told: a press of Alt then its
  release would open uwui's bar of menus. Print Screen and Korean's language keys, which Windows tells by their release alone, are
  told pressed, then released.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **The focus is told first, then the modifiers:** those held as it comes, all released as it goes. No other key held across the
  change is told then.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))

## Modifiers

- **They are Windows' own state of the keys** (`GetKeyState`), read at each key message, as the focus comes and at the end of a loop of
  Windows' own, and told once for each change, before the key that changed them. A record of the layer's own would leave one held:
  some releases never reach the window.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **AltGr is neither Control nor Alt.** Windows sends a left Control with it, at the same time: it is not told, pressed nor released.
  The right Alt is AltGr only on a layout that gives other characters with Control and Alt.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **The two Shift keys are told apart.** Windows tells one release for both held: it releases both, the first let go
  [late](../../debt.md). At each turn of the loop, a Shift or Windows key that the layer holds and that Windows finds up is told
  released.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))

## The system's own keys

- **Alt alone and F10 are the program's:** they open no menu of Windows', so that uwui's bar of menus answers them. Alt with a letter
  does not beep.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **Alt+F4, Alt+Space, Shift+F10's menu and the media keys keep Windows' meaning.** The key that completes Alt+F4 or Alt+Space is not
  told, nor is Alt's release then: Space would press a button, and Alt alone would open the bar of menus.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))

## Pointers

- **Touch and the pen are read from Windows' pointer messages, which the layer answers,** so that Windows makes no mouse message of
  them. A mouse message still marked as made from them is dropped. What a pen is to the program is on [the page of input](input.md).
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **A touchpad's pointer stays Windows',** which gives it as the mouse. So do the pointer messages of a window's activation, and those
  outside its client area but on [the bar's buttons](windows-bar.md).
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md),
  [ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))
- **Each point is told at the time that Windows counted for it** (`PerformanceCount`), on [the host's clock](time.md).
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **A finger that another window takes, or that Windows cancels, leaves without lifting,** so that it presses nothing.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md))
- **When another window takes the mouse's capture,** the pointer leaves first, then what was held is released: no button is clicked,
  and what was dragged drops nowhere.
  ([ADR-0339](../../adr/0339-windows-buttons-codes-on-uwuis-bar-their-messages-told-as-the-windows-input-snap-layouts-checked-on-the-hosted-machine.md))

## See also

- [Input and focus](input.md)
- [Input methods](input-methods.md)
- [uwui's bar on Windows](windows-bar.md)
- [uwui's windows on Windows](windows.md)
