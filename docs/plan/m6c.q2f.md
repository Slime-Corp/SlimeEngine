# M6c.Q2f — The editor at the display's rate

Its start says whether it waits for the editor's port onto uwui; uwui's desktop host already follows the rule
([ADR-0191](../adr/0191-input-in-sway-start-budgets-and-the-editors-rate.md)).

- **Goal.** The editor's input to present stays within one frame of 4.17 ms in motion, on a display
  at 240 Hz, and no image is drawn that the display does not show.
- **Crates.** Those that run the editor's frames when the milestone starts, the editor moved onto uwui
  ([ADR-0190](../adr/0190-uwuis-requirements.md)).
- **Delivers.** The rule of [uwui's desktop host](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/frames.md), in the place of [today's pacing](../rules/engine/frames.md),
  applied to the editor: its frames at the display's rate, on
  Wayland by the compositor's signal, on Windows and X11 by the refresh rate of the display that
  holds the window.
- **Done when.** The editor's input to present in motion is within its budget in a headless Yuna at
  240 Hz, its frames follow a display at 60 Hz, variable refresh rates are stated supported or not
  at a rate that does not divide the display's refresh, and it rests as before; CI is green, each
  job within 20 minutes.
- **How to test.** `scripts/input-to-present.sh --gpu`; `scripts/check.sh windowed`.
- **Measured.** Input to present, the frames' pacing at 60 and 240 Hz, rest; input to present and
  rest against the rivals' editors.
- **By hand.** Variable refresh rates on the owner's displays; the editor's rate on a
  Windows PC.
- **Debt settled.** A page of the editor's journal read on the editor's thread, which a slow disk
  may let take a frame ([`debt.md`](../debt.md)).
