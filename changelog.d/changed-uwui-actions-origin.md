- Each of uwui's actions carries its origin, the person or an agent by its session's number
  (`Action::origin`, `action::Origin`), which a literal `Action` now names; `uwui::agents::answer`
  takes the number of the agent's session, which `uwui-agent-channel` gives each request
  (`Incoming::session`); `RootSettings` gains `person` (ADR-0321).
- `uwui_agent::ProgramSession::receive` takes the program's door, and a function that says what
  the secret proves (`Proof`) in place of one that said whether it was the token;
  `Door::closed()` keeps the behaviour of before (ADR-0321).
