- The development channel is uwui's, `uwui-agent-channel`, under MIT OR Apache-2.0: a game listens at a
  Unix socket in `$XDG_RUNTIME_DIR/uwui-agents`, or at a named pipe on Windows, the user's alone,
  rather than on `127.0.0.1`; a connection of another user's process is closed before its hello. Its
  token is given in `UWUI_AGENT_TOKEN`, no longer `SLIME_DEV_TOKEN`, and the game announces
  `uwui-agent-channel <address>`. A game on Linux without `XDG_RUNTIME_DIR` does not listen, and
  none listens on macOS yet
  (ADR-0321).
- A request to a program that stopped is refused with "the program has stopped", no longer "the
  game has stopped", and the program logs each agent welcomed as "an agent connected to the channel
  for agents", with its process (ADR-0321).
