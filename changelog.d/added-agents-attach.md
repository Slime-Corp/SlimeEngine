- Agents attach to an engine's program already running, as its person consents: a program listens
  once the person turns it on, `UWUI_AGENTS=listen` as it starts or `Context::listen_for_agents`
  while it runs, which the editor's File > Listen for agents calls. Each agent without a token or a
  grant waits while the program asks the person, one at a time, *Refuse*, *Allow this time* or
  *Always allow this agent*; a grant lets it in again in a later run, the program keeping its hash
  by BLAKE3 in its state directory. A mark names the agents attached, with *Detach* and *Forget
  this agent*. While the prompt shows, an agent's keys and captures are refused. The engine's MCP
  server lists the programs that listen (`list_programs`) and attaches to one (`attach_program`),
  never again by itself once the connection is lost; `stop_game` detaches from it
  (ADR-0321, ADR-0333).
- uwui: the person's actions on a person's root, the prompt's answer and the mark's choices, are
  the host's (`Ui::take_person_actions`), never in `Ui::take_actions`; a prompt's buttons are
  disabled during its half second without actions, and `Ui::next_frame_due` asks for the frame
  that enables them (ADR-0333).
- `uwui-agent-channel`: `Listener::open` takes an optional token, a door (`uwui_agent::Door`) and the
  person's grants (`Grants`); `Listener::asked`, `allow`, `refuse`, `attached`, `detach`, `forget`
  and `set_asks` carry the person's consent; `Client::attach` attaches with a grant or none, and
  `Keys` keeps a tool's grants; `launch` removes `UWUI_AGENTS` from the program's environment.
  `uwui_agent::FromTool::Ask` gives what the tool reads (ADR-0333).
