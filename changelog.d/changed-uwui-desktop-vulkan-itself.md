- An application on `uwui-desktop` draws with Vulkan itself on Linux, and no longer holds wgpu: its
  program is smaller, starts sooner, and asks less of the processor for each frame
  (ADR-0400). `UWUI_POWER_PREFERENCE=high` has the fastest GPU draw, in place of
  `WGPU_POWER_PREF=high`: wgpu's variables change nothing there. Windows and macOS keep wgpu.
