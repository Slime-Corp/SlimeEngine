# 0384. X11's clipboard: a copy at the person's time, a read at the server's

- Status: Accepted
- Date: 2026-12-25

## Context

M6d.8a2 ([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d8a2--copy-and-paste-on-x11)) gives uwui's desktop host the
clipboard on X11, under the contract and the limits of
[ADR-0379](0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md):
every read through the system, the text carried within the loop's wait, each transfer with its end.
That decision left X11's own questions open.

X11 has no clipboard of its own. A program *owns* a selection, named `CLIPBOARD`, for one of its
windows, and gives its text to each program that asks, on a property of the asker's window. The rules
are the [Inter-Client Communication Conventions Manual](https://www.x.org/releases/X11R7.7/doc/xorg-docs/icccm/icccm.html)'s
(ICCCM), section 2, read on 2026-12-25:

- Whoever takes a selection names the server's time of the event that made it do so. The server
  refuses, without a word, a time older than the current owner's.
- Whoever asks for a text names a time too, and the owner refuses a request older than its copy. The
  constant `CurrentTime` is for neither.
- A text longer than a request goes in pieces (`INCR`): the owner writes one, the reader deletes it,
  the owner writes the next, an empty one last.

freedesktop's specification of the
[clipboard's managers](https://www.freedesktop.org/wiki/ClipboardManager/) adds how
a program that ends hands its copy over: it asks the owner of `CLIPBOARD_MANAGER` to take it.

## Decision

**A copy names the server's time of the person's last key, button or touch,** down or up. The layer
then asks who owns the selection, and holds the text only if it does: an older copy never takes the
place of another program's newer one. Before any input, nothing is copied.

**A read names the server's time as it is asked,** which the server tells when a property is written.
A program may read without a person's input, and one that asked at an older input's time would be
refused every text copied since. `CurrentTime` is never sent.

**Each read has a window of its own,** never shown, destroyed with it: what an owner writes after its
read was given up reaches no other read. Text is asked by its names in turn, the surest first:
`UTF8_STRING`, `text/plain;charset=utf-8`, `text/plain`, `STRING`, `TEXT`.

**`STRING` is given in Latin-1,** as the conventions ask, a question mark in place of what it lacks; it
is read as UTF-8 where it is valid, as a few programs write it, and else as Latin-1.

**A text of up to 512 KiB is given whole, on one property; a longer one in even pieces,** each of 256 to
390 KiB. GTK 4, to 4.24.1 at least, loses the whole text at a piece of 256 KiB or less that comes while it
waits, the last one included: it forgets the read that the piece itself made it ask
([reported](https://gitlab.gnome.org/GNOME/gtk/-/work_items/8598)). Tk refuses a property past 400,000
bytes, so that a text of 400,001 to 524,289 bytes does not reach it: no cut serves both, and far more
programs are on GTK 4.

**The other program's window is watched for as long as a transfer lasts,** and no longer. Its end ends
the transfer at once, and a text cut short is not pasted. A program at rest is woken by nobody else's
copy.

**The loop takes two events of the clipboard at a time,** a megabyte of its own text at most, then turns
the host. On Wayland a pipe that moves never turns it; on X11, a program that pastes its own long copy has
always another event waiting, which would hold its interface for the whole text.

**As the run ends well,** the layer asks the desktop's manager, if one runs, to take over what the
program still holds, and waits for its answer and its readers, 1 second at most. Without a manager, it
waits as on Wayland, 200 ms after a fresh copy: some managers only watch the selection.

## Alternatives considered

- **`CurrentTime`,** as many small programs do: simple, and against the conventions. A late copy then
  takes the clipboard from a newer one, and strict owners refuse the read.
- **A read at the last input's time:** right for a paste by the keys, wrong for a program that reads by
  itself.
- **XFixes' notices of each new owner:** the layer would know what the clipboard holds before it is
  asked, and every program at rest would wake at each copy on the desktop.
- **`TARGETS` asked first, then the best name:** one more exchange for each paste, for programs that
  nearly all give `UTF8_STRING`.
- **One window for every read, with a property for each:** fewer windows; a late answer could then
  reach the wrong read.
- **Pieces of one size, a short one last,** as most programs give them: no program on GTK 4 then pastes a
  long text, or by luck alone.
- **`arboard`, or a library of selections:** a thread and a connection of its own, and no way to follow
  the host's times or its end. `x11rb`, already there, is enough.

## Consequences

- A copy lives with its program, unless a manager runs, as for every X11 program.
- `TARGET_SIZES`, by which that specification would have an owner tell the size of each form, is not
  given: a manager takes the text without it.
- An application's `App::stop` may come up to a second after its windows closed, as on Wayland.
- Only `CLIPBOARD` is served. `PRIMARY`, the middle button's, waits with it for the desktop's settings
  ([ADR-0380](0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md)).

## Validation and reconsideration

`uwui-windowing`'s test `x11_clipboard` plays a program of the conventions under Xvfb, and
`uwui-desktop`'s test `rest` copies and pastes between two of its own. xclip, Tk, GTK 3, GTK 4 and Qt 6
read it and were read, once, by hand
([`measurements.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#m6d8a2-x11s-clipboard)). Reconsidered if a program that
people use follows the conventions otherwise, or once GTK 4's fault is mended.
