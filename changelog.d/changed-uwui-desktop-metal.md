- An application on `uwui-desktop` draws with Metal itself on macOS, and no longer holds wgpu
  (ADR-0400). Its images are the same. On the virtual Macs where it was measured, its first image
  comes in about half the time, and its own memory falls by an eighth to a quarter.
- `UWUI_POWER_PREFERENCE=high` has the fastest GPU draw an application on `uwui-desktop` on macOS,
  in place of `WGPU_POWER_PREF=high`; without it, the one that uses the least power draws, as before.
  wgpu's variables change nothing there.
- On macOS, a frame that the GPU fails, its memory short for a moment or its work too long, is drawn
  again by an application on `uwui-desktop` after a wait that doubles from 100 ms to 1.6 s. A GPU
  unplugged from the Mac is replaced by another.
