- uwui's desktop host serves agents, behind the feature `agents` of `uwui-desktop`, off by default:
  once the person turned listening on, `UWUI_AGENTS=listen` or the program's command,
  `Windows::listen_for_agents`, a tool attaches as the person allows it at a prompt, reads and
  drives the program's interface, runs the actions that it declares, and waits on it, a mark on each window naming the agents attached;
  captures are refused for now. `uwui_agent_channel::Uwui` holds the families that such a program
  serves (ADR-0336, ADR-0386).
- uwui's prompt and mark have colors of their own, which a look gives by the tokens `agents_panel`,
  `agents_border`, `agents_text`, `agents_muted`, `agents_button`, `agents_button_hover`,
  `agents_focus` and `agents_backdrop`; a program's style sheet gives them their fonts and nothing else, and they fit a
  small window. `uwui::agents::consent::Person` shows them and reads the person's answers for a host
  (ADR-0336).
