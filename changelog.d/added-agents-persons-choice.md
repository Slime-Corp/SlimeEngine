- The person chooses what an agent may do: the prompt of a program that an agent attaches to asks
  *Look*, chosen beforehand, or *Act*, and the mark shows each agent's level and changes it at once,
  with *asked to act* beside one refused for its level. *Always allow this agent* keeps the level
  with the grant, and lowering an agent lowers its grants. `attach_program` and `drive_played_game`
  tell the agent its level (ADR-0360).
- An agent that the person lowers, refuses, detaches or forgets in an editor is lowered or detached
  in the game that the editor plays too: `play/limit_agent`, `slime_app::Editing::limit_agent`
  (ADR-0360).
- `uwui-agent` and `uwui-agent-channel`: `Decision::AllowOnce` and `AllowAlways` carry a level, `Proof`
  says at which level a secret lets an agent in, `Welcome::level` and `Client::level` tell the tool
  the one that it starts at, `Attached` gives each agent's level and whether it asked to act,
  `Listener::look_only` and `detach_agent` take an agent's names (ADR-0360).
- uwui: in the mark, *Look*, *Detach* and *Forget this agent* act at the click that brings the
  window forward, which the half second without actions swallowed; *Act* still waits, and waits
  again as the mark's rows change, as the others do where the change moved them. *Look* clicked
  again answers an agent that asked to act (ADR-0360).
