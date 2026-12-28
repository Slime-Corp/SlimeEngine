- Each agent has a level: *look* reads everything and changes nothing, *act* does what a person could
  do in the program's window, the actions declared for agents included, and *everything*, runs saved
  and loaded at any path and the window minimized, stays with the tool that started the program. A request past it is
  refused with a code of its own, `Fault::NOT_ALLOWED`. An agent that the person lets in acts at
  most: attached so to a program already running, it is refused `slime-mcp`'s `save_game`,
  `load_game` and `minimize_game`. `uwui_agent::Level` and `Decision::LookOnly`
  and `LetAct`, `uwui_agent_channel::Families::asks`, `Listener::level`, `Incoming::level` and
  `Incoming::for_the_person` (ADR-0343).
- The keys that an agent holds down come up, and the steps that it asked for and that did not run are
  dropped, as its connection ends or the person lets it look alone (ADR-0343).
- `Token::for_agent` and `Token::for_the_person` in `uwui-agent-channel`: passes drawn from a program's
  token. An agent let into an editor enters the game that it plays at the level it has in the
  editor, no longer with the game's token (ADR-0343).
