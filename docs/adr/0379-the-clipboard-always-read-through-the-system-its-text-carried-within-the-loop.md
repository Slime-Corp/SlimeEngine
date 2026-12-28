# 0379. The clipboard always read through the system, its text carried within the loop

- Status: Accepted; supersedes in part
  [0255](0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md) (a pasted text's most)
- Date: 2026-12-25

## Context

M6d.8a1 ([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d8a1--copy-and-paste-on-wayland-and-windows)) builds the
clipboard of uwui's desktop host on Wayland and Windows. The contract with uwui is
[ADR-0255](0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md)'s: a text written in
the outputs, reads asked there by number, each answered by an event.

The facts, read in current sources and seen in the series' compositors on 2026-12-25:

- `arboard`, the engine's library, needs on Wayland the protocol of the clipboard's managers, which
  Mutter does not give, nor Yuna on an agent's seat. The core protocol's `wl_data_device` is given
  by every compositor to the program that holds the keyboard.
- A Wayland copy names the serial of a person's input. A compositor refuses an old one without a
  word. Mutter 50 also refuses, as silently, a second copy that names the same press: two copies in
  a row by keys held, or by a program after one click.
- On Wayland the text goes from program to program through a pipe, for as long as both live: the
  program that copied must answer, and its copy goes with it, unless the desktop keeps one. Of the
  series, Mutter does.
- Windows keeps the text itself. One program at a time opens the clipboard, and a history of copies
  or a remote desktop opens it at each change. A program may promise its text without giving it:
  Windows then asks it, 30 seconds at most, within the reader's call.

## Decision

**Every read goes through the system,** the program's own copy included. The host keeps no memory
that answers in its place: a copy that a compositor refused is never pasted as if it had been made.
On Wayland, a read first waits for the compositor to have handled the requests before it, so that a
read after a copy reads that copy.

**On Wayland, the core protocol's data device,** version 1 to 3.

- The program holds one text, the last that it copied, and gives that one to whoever asks. A second
  copy after the same press takes the first's place: the first is let go of before, without which
  Mutter 50 refuses the second.
- While another program has the keyboard, Mutter, niri and Yuna refuse a copy. The program then
  keeps the copy before, which gives the new text if it still holds the clipboard; else nothing is
  copied. A seat without a keyboard, a tablet's, counts as having it.
- The pipes never block and join the wait of the loop's one thread; one that moves does not turn the
  host. A transfer has its end: a read, after 5 seconds of silence or 30 in all; a write, after 30
  seconds in which nothing is taken; sixteen of each at once.
- As the run ends well, the program lets a desktop read a fresh copy: 200 ms after it was made, and
  1 second at most while a program reads. A run that fails, or panics, does not wait.

**On Windows, the text itself, given at once.** A clipboard held by another program is tried again
by a timer, for 1 second, the loop turning. A read runs on a thread of its own, which ends with it,
one at a time: another program's silence never holds the interface. It opens the clipboard for a
window of its own, as Windows may let two threads that name none in at once.

**What a text is.** UTF-8, or Windows' UTF-16, what is malformed replaced; its lines ended by a line
feed for the program, by a carriage return and a line feed for Windows. No byte is no text, not an
empty one, which would delete what is selected. A read takes 16 MiB at most, as UTF-8, or as many
units of Windows': past them it is answered with no text, and the log says so. ADR-0255's huge text
pasted whole holds below that bound, which stops a program that never ends its text from filling
the memory. The log never holds a text.

**The reads that the host cannot ask** (no clipboard, or 16 that wait) are answered with no text at
once, so that uwui never waits for nothing.

## Alternatives considered

- **The program's own copy pasted from its memory,** without the system, as many programs do:
  instant, and right even where a copy is refused; but the person then pastes here a text that no
  other program can, and a clipboard changed meanwhile without the program knowing is read stale.
- **A type of its own in the copy,** by which the program would know its own: the same fault, and a
  name that every other program sees.
- **The protocol of the clipboard's managers,** through `arboard` or by hand: it reads and writes
  without a person's input, which Mutter refuses by design; the core protocol serves everywhere.
- **A thread for Wayland's pipes:** simpler code there, but a second thread that owns the display's
  requests, for what `poll` already does.
- **Windows' text promised, then given when asked:** less memory for a copy never pasted; the
  program must then answer from within its loop, and as it ends.
- **A read on Windows' loop:** no thread, the interface held up to 30 seconds by another program.

## Consequences

- On a desktop without a manager of the clipboard, a copy goes with the program, as for every
  Wayland program: seen in Yuna, sway and KWin run bare.
- A program that copies then ends takes up to 1 second more, its windows closed already;
  `App::stop` comes after it.
- On Wayland, a copy made before a window of the program had the keyboard or a press does nothing, nor
  one that names an older input than another program's copy.
- The last text that a program can copy is in `App::close_requested`, or the step that closes its last
  window: what `App::stop` copies goes nowhere.
- X11 follows in M6d.8a2; until then, and on macOS, the host has no clipboard.
- The middle button's paste is not built
  ([ADR-0380](0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md)).
- The engine keeps `arboard` until it moves onto this layer
  ([ADR-0279](0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md)).

## Validation and reconsideration

`uwui-desktop`'s test `rest` copies and pastes between two programs in each compositor of the series,
and its test `windows` with another program on CI's Windows. The transfers' bounds are tested on
pipes. Reconsidered if a compositor stops giving `wl_data_device` to the focused program, or if
people paste texts past the bound.
