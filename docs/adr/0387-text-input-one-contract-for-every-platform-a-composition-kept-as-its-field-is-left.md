# 0387. Text input: one contract for every platform, a composition kept as its field is left

- Status: Accepted; supersedes in part [0145](0145-text-edited.md) (a composition that the focus
  leaves);
  superseded in part by [0402](0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md) (a text given while an input method composes)
- Date: 2026-12-26

## Context

M6d.8b ([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d8b--input-methods-on-wayland)) gives uwui's desktop host
input methods on Wayland, and fixes the contract that Windows' will serve at M6d.8c. An input method
*composes* a text, shown in the field before it is part of it, then *commits* it.

Two platforms were tried first, by programs thrown away:

- **Wayland's `text-input-v3`,** with fcitx5 in sway and KWin and with IBus in GNOME Shell. It tells
  states: the field's text, its caret's box, what is composed, each applied whole at a `done`.
- **Windows' Text Services Framework (TSF),** with Microsoft's Japanese, Chinese and Korean methods
  on a hosted machine. It asks questions in the middle of the program's own calls, and edits a text
  that the program holds.

What they taught:

- `disable` and `enable` sent together, in the middle of a syllable: GNOME sends the syllable after
  both, and it is written in the next field. The `done` names the older commit.
- niri and COSMIC, by their library Smithay, may name the commit 0 in a `done` that is good to
  apply.
- Yuna sends a `done` with its method's edits alone, and none for a program's own commit.
- Each compositor that answers a commit repeats what is composed: a program that answered back would
  never rest.
- When the window loses the keyboard, KWin writes what was composed; sway, Yuna and GNOME tell only
  that the method left. ADR-0145 dropped the text composed.
- TSF takes a text that the program inserts beside a composition into that composition, and may lose
  it as the composition is dropped.

## Decision

**A composition that ends without its method's word is kept as typed text**: the focus went to
another field or another window, the input method went, or a press or the program moved the
selection. The owner's choice of 2026-12-26, on every platform and in the engine's host too. A text
that the program gives in place of the field's takes the composition away with the old text.

**The contract between the platform layer and its host is a field and its edits**
(`uwui-windowing`):

- The host tells that a field *starts* to take text in a window, that it changed, that it stopped
  (`Layer::start_text`, `update_text`, `stop_text`). The field is its purpose, text or secret,
  whether it takes several lines, the text around its selection without what is composed, and one
  box: the caret's, or that of the *clause* being converted.
- The layer gives an edit whole (`Input::Text`): so many bytes deleted around the selection, a text
  committed, a text now composed and the part of it marked. The host applies it in that order.
- Each start has a name, which its edits carry. An edit for an older start reaches no field.
- The layer keeps what the host last told. It answers its platform from it, and asks the host
  nothing.
- Anything but the method that changes the text while it composes starts the input anew.

**On Wayland, a new input waits until the compositor ended the last:** `disable`, then
`wl_display.sync`, then `enable`. What comes between reaches no field. A `done` older than the
commit that turned the input on is left, until one that is not came; from then on every `done` is
applied, whatever commit it names. What changed of the field is told once a turn, at once, and only
if it differs.

**A secret is told as a secret, and its text never.** So is a field that ever held one, for as long as
it lives: a person asks to see a password, empties it, types it again or takes it back. A field that
turns from a password into an ordinary one, under the same key, stays told as a secret.

**A field shows what is composed underlined, and the clause under a line twice as thick.** The caret
is hidden where the method hides it. The method's window is placed beside the clause.

## Alternatives considered

- **The composition dropped,** as before. The person loses words that they saw in the field.
- **What is composed and what is committed as separate events,** as winit gives them: their order
  within a `done` is lost, and the interface may draw a state between the two.
- **The host asked at once, by a call of the layer:** TSF needs an answer in the middle of the
  layer's own calls, where the host is lent
  ([ADR-0279](0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md)).
  The copy that the layer keeps answered every question that the trial saw.
- **`disable` and `enable` together,** or `enable` alone: the syllable in the wrong field, or the
  composition carried on there.
- **A change told only once a `done` counts every commit,** as the protocol's text would have it:
  nothing would ever be told in Yuna.
- **An event that says that the method left,** for the host to decide: every host would have to do
  the same; the layer commits what was composed instead, by an ordinary edit.
- **A text input for each field or window:** the protocol gives the method to the one of the seat
  that has the keyboard; several add states and remove none.
- **IMM32 on Windows:** older and simpler; TSF served the contract, and is what Windows' own fields
  use.

## Consequences

- M6d.8c serves the same contract. It will need one addition, where the text told starts in the
  whole field; the types take additions without breaking a host.
- An edit that commits, composes and deletes nothing leaves the selection as it is; one that empties
  what was composed ends it.
- One box is told, not one for each character: a method that asks for another range's gets that box.
- A field of one line takes the line feeds and carriage returns of a method as spaces.
- The person's undo takes a committed text back with what was typed before it, as it does letters.
- What stays open is in [`debt.md`](../debt.md).

## Validation and reconsideration

Tested without a compositor for the rules, and through an input method that a test drives in Yuna,
sway and KWin ([`compositors.md`](../compositors.md)). Tried by hand, headless, on 2026-12-26: Mozc,
Pinyin and Hangul by fcitx5 in sway and KWin, Hangul by IBus in GNOME Shell, and Microsoft's three
methods against the same contract in the trial. Not run: niri and COSMIC, whose rule was read in
Smithay's source, and an on-screen keyboard. Reconsidered if a method of Windows or macOS needs what
a field and its edits cannot say.
