- uwui's desktop host writes a trace where `UWUI_TRACE` names a file: each frame and each input to
  the present of the image after it, in the Chrome Trace Event format. A blank window, drawn by the
  same host and nothing else, `uwui-desktop`'s example `blank`; and `scripts/host-cost.py`, which
  measures what an application costs above it: start, memory, binary, rest and input to present, in
  a headless sway at 240 Hz (ADR-0307, ADR-0406).
