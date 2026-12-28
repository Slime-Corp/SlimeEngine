- The editor keeps who made each step, undid it or did it again, the person or an agent, and when
  (`slime_editor::Signature`, `HistoryStep`): in its history, in its journal, whose version is now
  2, and through a recovery. The history panel names the agent beside its step. A journal of
  version 1 is recovered, its authors unknown, and goes on as version 2; an editor of before refuses
  version 2 and leaves it as it is (ADR-0340).
- `editing/history` gives the author and the time of each step (`EditorHistory::done_by`,
  `undone_by` and `agents`), and `slime-mcp`'s `editor_history` says them (ADR-0340).
- `Incoming::agent` in `uwui-agent-channel`: the agent that made a request. `Context::author` in
  `slime-app`: who made an action of the interface, from its origin (ADR-0340).
- The engine's log says what an agent changed in a world, in the editor and on an interface, with
  the agent's name, never the values that it gave (ADR-0340).
