- **Breaking.** `run_action` and `list_actions` take the place of `slime-mcp`'s `run_operation` and
  `list_operations`, and of the interface family's `command`; an agent that the person lets act runs
  the actions declared for agents, where a command by its name was kept for the tool that started the
  program. The versions of the families go up: `interface` 6, `editing` 4, `world` 3, `play` 2
  (ADR-0386).
- No agent resets the editor's layout nor changes its set of keys: `view.reset_layout`,
  `view.keys_default` and `view.keys_blender` are the person's (ADR-0386).
- **Breaking.** `slime_app::Editing` gains `actions` and `run`, and `slime_editor::HistoryStep` says
  whether an earlier run made the step (ADR-0386).
