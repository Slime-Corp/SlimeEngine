- An application on `uwui-desktop` draws with Direct3D 12 itself on Windows, and no longer holds
  wgpu (ADR-0400). Its images are the same, and its program is more than a third smaller. Drawn by
  the processor, where it was measured, its first image comes in about half the time, and its own
  memory falls to an eighth. No compiler of shaders is looked for anymore: a program ships no
  `dxcompiler.dll` beside it.
- `UWUI_POWER_PREFERENCE=high` has the fastest GPU draw an application on `uwui-desktop` on Windows,
  in place of `WGPU_POWER_PREF=high`. wgpu's variables change nothing there: `WGPU_BACKEND` no longer
  names another graphics interface.
- An application on `uwui-desktop` needs Windows 10 version 1803, of 2018, or a later one. Where no
  GPU has Direct3D 12, Windows' own renderer draws on the processor.
