- uwui is in a repository of its own, [Slime-Corp/uwui](https://github.com/Slime-Corp/uwui), and the
  engine takes it from there at one exact commit (ADR-0276, ADR-0194). `slime-app` gives `uwui` and
  `uwui_render` again: a program built on the engine names them `slime_app::uwui` and
  `slime_app::uwui_render`, never by a dependency of its own, whose types would be others.
