# 0389. Windows' input methods through TSF on the `windows` crate, the host's word held while a method composes

- Status: Accepted; supersedes in part [0255](0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md) (the deletion around the caret)
- Date: 2026-12-26

## Context

M6d.8c ([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d8c--input-methods-on-windows)) serves on Windows the
contract that [ADR-0387](0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md) fixed: the host tells a field, the layer gives whole edits. Windows' input
methods, its emoji panel, its dictation and its touch keyboard all write through the *Text Services
Framework* (TSF), a set of COM interfaces.

- `windows-sys`, which the layer speaks Win32 by, holds no COM interface.
- TSF asks for the text, and edits it, within any call: the layer's own to TSF, Win32's as it reads a
  message, where TSF gives a method its keys before the window has them, or another process's. The
  host is reached within the layer's wait alone.
- TSF takes a text that the program inserts at the edge of a composition into that composition, seen
  6 times out of 6. Microsoft's Pinyin method then dropped both.

## Decision

**The `windows` crate, for TSF alone,** with `windows-core`, which its attribute that implements an
interface names: the owner's choice of 2026-12-26. The layer keeps `windows-sys` for the rest. Both
follow the version that wgpu asks, 0.62, so that one copy is built.

**A copy of the field answers TSF** (`win32_text::FieldCopy`, which knows neither Win32 nor COM, so
that every platform tests it). It takes TSF's edits at once, and gives all that they did since the
last turn as one edit.

**While a method composes, the host's word waits.** The copy keeps it, and tells TSF once nothing is
composed; the text's place on the screen is told at once. An edit given meanwhile stands over it.

**A turn follows each key, each press and each edit while a field takes text,** before the next
message is read: the method's next edit counts on the host's word of the last. So that images do not
hold the keys back, a turn says that more input waits (`Happened::more`), and the host draws with the
next, a twentieth of a second later at most.

**The host turns within a loop that a method runs of its own.** Microsoft's Korean method reads the
thread's messages itself while its list of Chinese characters is open: a message that the layer did
not read turns the host there, as within Win32's own loops.

**A secret has no document in TSF:** no method, panel or dictation writes in it, and it takes the keys
as they are, as Windows' own fields of a password do.

**TSF's focus is watched, and taken back.** TSF hears that the keyboard is the program's by a message
of its own, up to a quarter of a second after it starts. It then gives its focus to a document of
Windows' own, whatever the layer gave it meanwhile: a method wrote elsewhere, in 25 of 290 starts where
a second field followed the first at once. A sink of TSF's tells the layer, which gives the focus back
before the next key is read.

**The contract gains three words,** which Wayland leaves at rest:

- `TextField::start`, where the text told starts in the whole field: a method holds places in it,
  which a long text's part slides under.
- `TextEdit::delete_selection`, for a method that deletes the selection and writes nothing.
- `TextEdit::write_after`, a text written after the caret, for a method that composes in the middle
  of a word: Korean's, writing the first syllable of two as a Chinese character.

In uwui, `Input::EditAround { before, after, selection, write_after, unit }` takes the place of
`Input::DeleteAround`: it deletes `before` units before the selection, or before the composition while
one is shown, and `after` units after it, then writes `write_after` there, which the caret stays
before. The composition stays, and the selection unless `selection` deletes it. A count past the
text's end stops there; one that ends inside a character deletes up to that character alone. One edit,
which typing joins in one undo; the composition is taken out first and put back, so that the undo
gives back the text without it. Android's count from the selection while composing is its host's to
translate.

## Alternatives considered

- **IMM32,** older, on `windows-sys`: no new crate, but not what the emoji panel and dictation write
  by. It stays the way back.
- **TSF's interfaces declared by hand** on `windows-sys`: some 15 interfaces, their order and their
  counts kept by us in `unsafe`, for what a maintained crate, already built for wgpu, gives.
- **The host's word told beside the composition,** the character next to it told as written again so
  that TSF leaves the composition alone. Built, then dropped: with no character there, TSF still
  took the text in, and what was composed had to be cut in two. Firefox and Chromium hold it too.
- **A password told by TSF's input scope:** Microsoft's Pinyin and Korean methods then stayed in Latin
  letters in the next field.
- **Each window tied to its field's document** (`ITfThreadMgr::AssociateFocus`), so that TSF finds it by
  itself: 2 starts of 50 still lost it.
- **`TS_E_NOLAYOUT` until each new box is told:** Firefox never answers it to Microsoft's Japanese
  method. It is answered only while no box was ever told.
- **The turn left to come once the messages are read:** a digit and a letter typed at once were read
  together, and the method composed before the digit was in the text.

## Consequences

- The first field that takes text starts TSF; a program without one pays nothing. Figures:
  [`dependencies.md`](../dependencies.md).
- TSF does not start on a thread that the program put in COM's apartment of several threads: no
  method writes there.
- Microsoft's Japanese and Chinese methods leave their text in place as the program ends their
  composition, in the 14 cases logged. The layer still writes what is composed itself, before the
  focus goes: a method may do otherwise.
- One place composes at a time; a second composition is refused.
- What stays open is in [`debt.md`](../debt.md).

## Validation and reconsideration

`win32_text`'s tests play random edits of both sides. `tests/tsf.rs`, on CI's Windows, plays a method
through the thread's real TSF: its keys, its own loop, another program, a closed run. A test of
`uwui-desktop` types with Microsoft's Japanese method there. Tried on a hosted Windows Server 2025 on
2026-12-26, by captures and by what the fields held: Microsoft's Japanese, Pinyin and Korean methods,
the emoji panel, the touch keyboard, dead keys and AltGr. Not tried: dictation, which needs a
microphone, Microsoft's Bopomofo, which composes nothing on that machine, in its Notepad either, a
second screen and other scales.
Reconsidered if a method needs what the contract cannot say, or if wgpu leaves the `windows` crate.
