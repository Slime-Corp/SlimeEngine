- `slime-mcp`: a call of `run_tests` or `cook` that its agent cancels, or that the server's end leaves, by Ctrl+C or a
  signal too, stops cargo and all that it started; on Windows, cargo alone. The server keeps only the end of what they write.
- `slime-mcp`: a game that hangs, even before it answers for the first time, ends with the server. A second Ctrl+C or signal
  leaves it two seconds to save, then ends both.
- `slime-mcp`: a game's log is closed to the machine's other accounts, and removed once the game is stopped.
