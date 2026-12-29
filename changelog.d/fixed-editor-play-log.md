- One line that is not UTF-8 in a played game's log, as a driver may write, ended the console, and stopped
  the game as it wrote the next. A line is now cut at 64 KiB.
- *Stop* while the game starts is no longer told as a failure.
