# Input methods: one contract for every platform

Concerns: `crates/uwui-desktop/src/text_input.rs`, `crates/uwui-windowing`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

An *input method* types what a keyboard has no keys for: Chinese, Japanese or Korean, emoji, dictation. It *composes* a text,
shown in the field before it is part of it, then *commits* it. This page says what becomes of that text, then how uwui's
desktop host (`uwui-desktop`) and its platform layer (`uwui-windowing`) bring it. The engine's host [goes through
winit](../engine/engine-host.md): of these rules, those of *In a field* alone are its.

## In a field

- **A composition that ends without its method's word is kept as typed text:** the focus went to another field or another
  window, the method went, or a press or the program moved the selection. Nobody loses words that they saw in the field.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **What is composed shows under a line,** in place of the selection, which it deletes as it starts, as typing does. The
  *clause* that the method converts is under a line twice as thick, and the method's window is placed beside it. The caret is
  hidden where the method hides it. ([ADR-0145](../../adr/0145-text-edited.md),
  [ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **While a method composes, the keys that reach the field are its own,** and edit nothing.
  ([ADR-0145](../../adr/0145-text-edited.md))
- **What a method commits is as typed:** one undo takes it back with the letters before it. A field of one line takes its line
  breaks as spaces.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))

## Secrets

- **A secret is told as a secret, and its text never.** So is a field that ever held one, for as long as it lives: a person
  asks to see a password, empties it, types it again or takes it back. It stays one though the program makes it an ordinary
  field, under the same key. The engine does not tell it yet ([known debt](../../debt.md)).
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **On Windows, no method writes in a secret,** nor the emoji panel, nor dictation: it takes the keys as they are, as Windows'
  own fields of a password do.
  ([ADR-0389](../../adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md))

## Between the host and the layer

- **The host tells a field:** that it starts to take text in a window, that it changed, that it stopped (`Layer::start_text`,
  `update_text`, `stop_text`). It gives its purpose, text or secret, whether it takes several lines, the text around its
  selection without what is composed, and one box, the caret's or the clause's.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **The layer gives each edit whole,** `Input::Text`: what is deleted, what is committed, what is composed now, which the host
  applies in that order. Told apart, the interface could draw a state between two of them.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **The layer asks the host nothing:** it answers its platform from what the host last told. Windows asks in the middle of the
  layer's own calls, where the host cannot be reached.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **Each start has a name, which its edits carry.** An edit for an older start reaches no field.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **Anything but the method that changes the text while it composes starts the input anew.** uwui tells its host so by
  `InputMethod::On`, as each time a field starts to take text.
  ([ADR-0253](../../adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md),
  [ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))

## Wayland

- **A new input waits until the compositor ended the last:** `disable`, then `wl_display.sync`, then `enable`. What comes
  between reaches no field. With no wait, GNOME writes the last syllable in the next field.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **A `done` older than the commit that turned the input on is left,** until one that is not comes. From then on every `done`
  is applied, whatever commit it names: some compositors name an older one.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))
- **What changed of the field is told once a turn, at once, and only if it differs.** Compositors answer each commit: a
  program that answered back would never rest.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md))

## Windows

- **The layer uses the Text Services Framework (TSF),** by which the emoji panel, dictation and the touch keyboard write too,
  not the older IMM32. It does so by the crate `windows`, for TSF alone, and by `windows-sys` for the rest. `windows` stays at
  the version that wgpu asks, so that one copy is built.
  ([ADR-0389](../../adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md))
- **A copy of the field answers TSF,** `win32_text::FieldCopy`. It takes TSF's edits at once, and gives all that they did
  since the last turn as one. It knows neither Win32 nor COM, so that every platform tests it.
  ([ADR-0389](../../adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md))
- **While a method composes, the host's word waits.** The copy tells it to TSF once nothing is composed, but the text's place
  on the screen at once; an edit given meanwhile stands over it. Else TSF takes a text written beside a composition into it,
  and a method may drop both.
  ([ADR-0389](../../adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md))
- **A turn follows each key, each press and each edit while a field takes text,** before the next message is read: the
  method's next edit counts on what the host last told. When more input waits (`Happened::more`), the host draws with the next
  turn, a twentieth of a second later at most.
  ([ADR-0389](../../adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md))
- **The host also turns within a loop that a method runs of its own,** as Microsoft's Korean method does while its list of
  Chinese characters is open.
  ([ADR-0389](../../adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md))
- **TSF's focus is watched, and taken back** before the next key is read. A moment after it starts, TSF gives it to a document
  of Windows' own, where a method would write.
  ([ADR-0389](../../adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md))
- **The layer itself writes what is composed before the focus goes.** Microsoft's methods leave it in place; another may not.
  ([ADR-0389](../../adr/0389-windows-input-methods-through-tsf-on-the-windows-crate-the-hosts-word-held-while-a-method-composes.md))

## X11

- **No input method on X11,** the owner's choice: nobody composes Chinese, Japanese or Korean there. It is reconsidered if a
  person asks for it.
  ([ADR-0380](../../adr/0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md))

## Not built yet

- **A text that the program gives while a method composes** [waits](fields.md#with-uwuis-first-stage), with uwui's first
  stage. Until then it takes the composition away with the old text.
  ([ADR-0387](../../adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md),
  [ADR-0402](../../adr/0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md))
- **macOS** has none until [M6d.7d3](../../plan/m6d.7d3.md), after uwui's 1.0.
  ([ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md),
  [ADR-0380](../../adr/0380-m6d8-cut-by-subject-in-five-the-middle-buttons-paste-with-the-desktops-settings.md))

## See also

- [Fields and secrets](fields.md)
- [The host's API](host-api.md): the questions about the text around the caret
- [How the engine follows uwui](../engine/following.md): its move onto this layer
