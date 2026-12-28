# The clipboard

Concerns: `crates/uwui/src/host.rs`, `crates/uwui-windowing/src/clipboard.rs`, `crates/uwui-windowing/src/transfer.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How a text is copied from uwui's fields or by its program, and pasted: first what uwui, the crate `uwui`, and its *host*, what
runs the interface, promise each other; then how uwui's desktop host reaches each system's clipboard, in the crate
`uwui-windowing`. The engine is [a host of its own](../engine/engine-host.md), on the library `arboard`. The clipboard holds
text alone.

## Between uwui and its host

- **uwui never touches the clipboard: its host does.** What is copied waits in `Outputs::clipboard_write`, the last text
  alone. A paste asks a read, numbered, in `Outputs::clipboard_reads`, and an event answers it later, `Input::ClipboardText`.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **The host reads the outputs after each event that the interface took, within the platform's own handler of it:** a web page
  may write its clipboard only there. It writes before it reads, so that a paste gives what was just copied.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **An answer pastes only in the field that asked, if it did not lose the focus since.** Once the focus leaves a field, by any
  path, its reads are dropped. Two pastes are two reads, and each answer pastes at the caret as it comes.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **A program copies and pastes without a field,** by `Ui::write_clipboard` and `Ui::read_clipboard`. Both go through the
  window that had the last key or button: Wayland and the web tie the clipboard to the person's gesture. The answer is an
  action, `ActionKind::ClipboardText`, wherever the focus went. ([ADR-0162](../../adr/0162-creating-copying-and-arranging.md),
  [ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md),
  [ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md))
- **Nothing waits for ever.** A read that the host cannot ask is answered at once with no text. At most 16 wait; past them the
  oldest is dropped, the program told with no text if it was its own.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md),
  [ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))
- **A platform that fires events of its own for copy, cut and paste, as the web does,** is told by its host
  (`Ui::set_clipboard_events`). uwui then leaves those keys to it, and the host gives its events: `Input::Copy`, `Cut` and
  `Paste`. ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **A cut deletes the text even where the host has no clipboard,** which uwui does not know: the undo gives it back.
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **A paste while an [input method](input-methods.md) composes** keeps what it composed as typed, ends its input, then pastes
  after it. ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **A long text is pasted whole,** within the desktop host's bound below; its costs are [known debt](../../debt.md).
  ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md),
  [ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))

## In uwui's desktop host

- **Every read goes through the system, the program's own copy included.** The host keeps no text that answers in its place: a
  copy that the system refused would be pasted as if it had been made. On Wayland, a read first waits until the compositor has
  handled what was asked before it.
  ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))
- **Another program never holds the interface.** On Linux, the texts move within the one wait of the loop, and never block it.
  On Windows, each read has a thread that ends with it, one read at a time. Each transfer has an end, whatever the other
  program does. ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md),
  [ADR-0384](../../adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md))
- **What a text is:** UTF-8, what is malformed replaced, each line ended by a line feed for the program, by a carriage return
  and a line feed for Windows. No byte is no text, not an empty one, which would delete what is selected. Past 16 MiB, or as
  many of Windows' units, a read gives no text, and the log says so.
  ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))
- **The log never holds a text.**
  ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))
- **As a run ends well, a fresh copy is let be read,** a second at most; X11's is handed to the desktop's clipboard manager,
  if one runs. A run that fails or panics does not wait.
  ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md),
  [ADR-0384](../../adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md))

## Wayland

- **The core protocol's data device,** which every compositor gives to the program that has the keyboard; not the protocol of
  the clipboard's managers, which some do not give.
  ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))
- **The program holds one text, the last copied,** and gives that one to whoever asks. A second copy after the same press lets
  go of the first before, or Mutter refuses it.
  ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))
- **While another program has the keyboard, some compositors refuse a copy.** The program keeps the copy before, which gives
  the new text if it still holds the clipboard.
  ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))

## X11

- **A copy names the server's time of the person's last key, button or touch; a read, the server's time as it is asked.**
  Never "now", X11's zero: a late copy would replace a newer one, and strict programs refuse such a read. The host holds a text
  only if the server then says that it owns the clipboard.
  ([ADR-0384](../../adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md))
- **Each read has a window of its own,** destroyed with it, so that a late answer reaches no other read.
  ([ADR-0384](../../adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md))
- **A long text goes in even pieces,** never a short one last: GTK 4 loses the whole text at a short piece.
  ([ADR-0384](../../adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md))
- **The other program's window is watched while a transfer lasts, and no longer.** Its end ends the transfer, and a text cut
  short is not pasted. No other program's copy wakes a program at rest.
  ([ADR-0384](../../adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md))
- **The host has a turn after every two events of the clipboard:** a program that pastes its own long copy always has another
  waiting. ([ADR-0384](../../adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md))

## Windows

- **The text itself is given at once,** never promised: Windows would ask the program for it within its loop, and as it ends.
  ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))
- **A clipboard that another program holds is tried again,** by a timer, for a second, the loop turning. A read opens it for a
  window of its own, since Windows may let in at once two threads that name none.
  ([ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))

## Not built yet

- **The middle button's paste,** of what is selected on Wayland and X11, comes with the desktop's settings, at uwui's first
  stage, so that it follows the person's choice from its first day. Until then the middle button pastes nothing.
  ([ADR-0380](../../adr/0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md),
  [ADR-0384](../../adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md))
- **macOS** has no clipboard in the desktop host until
  [M6d.7d3](../../plan/m6d.7d3.md), after uwui's 1.0.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md),
  [ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))
- **A paste that the platform gives while no field has the focus** reaches the program with the first host whose platform
  gives one, the web's or macOS's. ([ADR-0255](../../adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md))
- **The engine keeps `arboard`** until [its port](../engine/following.md) onto uwui's windowing layer.
  ([ADR-0279](../../adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md),
  [ADR-0379](../../adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md))

## See also

- [Fields and secrets](fields.md): a secret is never copied nor cut
- [The host's API](host-api.md)
- [Linux: Wayland and X11](linux.md), [uwui's desktop host](desktop.md)
