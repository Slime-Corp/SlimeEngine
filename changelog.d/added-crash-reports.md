- A crash leaves a report on the user's machine: the editor and the games write one, a text of how
  the run ended, its panics with their backtraces, or what and where the system says that it crashed
  when it is no panic, on Linux and Windows, the versions, the system, the GPU and its driver and
  the last lines of the log, in `crashes` of their folder of the user's state directory; the next
  start says where it is, in the log, and in the editor in a notice of its window. Nothing leaves
  the machine, the user's home folder is written `~`, and the hours of use and the crashes are
  counted beside. A game asks for them with one call (`slime_app::keep_crash_reports`), and [these
  rules](../docs/rules/engine/crash-reports.md) say what they hold. `slime_gfx::Gpu::driver` tells
  the driver and its version.
