# Play: a game run, edited and built again from the editor

Concerns: `crates/slime-editor/src/play.rs`, `crates/slime-editor/src/session/play.rs`

**Not checked yet: where the two differ, [the ADRs rule](../README.md#pages-not-checked-yet).**

How the editor starts a game on the level that it edits, what reaches that game while it runs, and what happens when its code
changes. In `slime-editor` (`play.rs`, `session/play.rs`).

## The game's process

- **The game runs in a process of its own,** its own program, which the editor drives over the
  [development channel](engine-channel.md): a game that crashes does not take the editor with it.
  ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md))
- **This stays while two conditions hold,** else running the game in the editor's process is decided again: a game already compiled
  gives control within its [budget](quality-bar.md) after Play is asked, on its largest level; and what the channel shows of a
  running game is enough for the editor.
  ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md))
- **The game draws in its own window,** which receives the keyboard and the mouse. Showing it inside the editor's is weighed again
  with the native GPU backends, which can share an image between processes, or sooner if two windows prove a real hindrance.
  ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md))
- **A toolbar above the viewports** holds Play's controls, [operations](editor-program.md) that agents run by name, as `play.start`.
  ([ADR-0164](../../adr/0164-play.md))
- **The editor's window never waits for the game.** Threads of Play's own build it, start it, drive it and read its log.
  ([ADR-0164](../../adr/0164-play.md))
- **No game is left behind.** Stop asks the game to stop, and kills it ten seconds later if it still runs. An editor that quits
  kills the game; if it crashes, the game's standard input closes, which ends the game. A game that ends by itself is told to the
  user, and the editor goes on. ([ADR-0164](../../adr/0164-play.md))
- **The game's log is read from its standard error,** never over the channel, which a hung game would hold: a crash's last lines
  are kept. The console shows it. So does the editor's own log, where agents read it, with each start, refusal and end of Play.
  ([ADR-0164](../../adr/0164-play.md))
- **The editor never asks the game how its time stands:** the game tells each change, whoever made it, by the event `play/time`.
  A game that does not declare this event is ended, with a message that says so.
  ([ADR-0254](../../adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md))
- **A closed connection does not prove that the game ended:** Play looks at the process each second, and kills no game for it alone.
  ([ADR-0254](../../adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md))

## The level that it plays

- **The game plays the level as the editor holds it,** steps not written included. Play writes the level's files into a new
  directory of its own; `SceneLibrary::of`, by which a game makes its library of scenes, reads them in place of the cooked ones,
  except in a build for shipping. ([ADR-0164](../../adr/0164-play.md))
- **Play neither writes nor cooks the user's files.** The game saves into Play's directory, never over the player's save; the
  directory is removed once the game ended, or as the editor quits. A prefab made since the last cook must be cooked before it
  plays. ([ADR-0155](../../adr/0155-the-editors-design.md), [ADR-0164](../../adr/0164-play.md))

## Editing while it runs

- **Each step made, undone or done again reaches the running game,** as the texts of the commands that it applied, one request
  for each step. Those made while the game starts are sent once it runs. ([ADR-0165](../../adr/0165-editing-while-playing.md))
- **A gesture is sent once it ends,** not at each frame of the drag. Play does not start during one, since its cancel would not
  reach the game. ([ADR-0165](../../adr/0165-editing-while-playing.md))
- **What the game refuses is told** to the user. The level keeps the whole step, the game the commands before the one refused: they
  then differ. That a step wrote over what the run changed is not told.
  ([ADR-0165](../../adr/0165-editing-while-playing.md))
- **An undone deletion does not reach the game,** as no text holds what it restores: the user is told.
  ([ADR-0165](../../adr/0165-editing-while-playing.md))
- **No other level opens while a game plays:** its steps would not reach that game.
  ([ADR-0165](../../adr/0165-editing-while-playing.md))

## The game built again

- **Cargo builds the game as Play starts it,** as `Program::build` says, in the profile of the editor's own program. Stop gives the
  build up; one that fails ends Play. Without `Program::build`, as for a game shipped built, Play starts the program beside the
  editor's. ([ADR-0166](../../adr/0166-building-the-game-again.md))
- **A change of the code builds the game again** while it plays on, the controls and the steps still reaching it. Play looks each
  second at the sources that cargo lists for it, and at cargo's manifests and locks above them.
  ([ADR-0166](../../adr/0166-building-the-game-again.md))
- **The new build goes on with the run:** the game saves its run and stops, and the new build starts on that save, its time paused
  or at its speed as before. Play does not write the level again: the save holds the steps sent, and a level with them too would
  create things twice. What saves leave out starts again. ([ADR-0166](../../adr/0166-building-the-game-again.md))
- **A game that does not save its run starts a new one,** on the level as the editor then holds it; the user is told why.
  ([ADR-0166](../../adr/0166-building-the-game-again.md))
- **A build that fails leaves the game playing** its last build. A new build that does not start ends Play, and the run's save is
  lost. ([ADR-0166](../../adr/0166-building-the-game-again.md))
- **A component whose shape changes** needs the game's editor built and started again too, which Play does not do. The run's save
  is then read as [one of an earlier version](saves.md#loading). ([ADR-0110](../../adr/0110-how-the-editor-runs-a-games-code.md))

## Agents in the game

- **An agent has in the game the level of rights that it has in the editor:** `editing/played` gives it the game's address and a pass
  for it alone, never the game's token.
  ([ADR-0343](../../adr/0343-m6d9a3b-cut-in-three-an-agent-looks-or-acts-the-rest-the-starting-tools-passes-drawn-from-its-token.md),
  [ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))
- **What the person takes away in the editor is taken away in the game** (`play/limit_agent`): at once if it runs, as it starts
  if it is being built. The game takes this only from the tool that drives it for the person. Refusing a newcomer, or letting it in
  to look, takes nothing there from an agent of the same names that stays attached.
  ([ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))
- **What the person gives back in the editor, they give in the game too,** at the game's own mark of agents. An agent detached,
  then allowed again, enters once the game is played again, since a game asks no one.
  ([ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md))

## Not built yet

- **Keep a value:** a value read in the running game made a step of the level, at
  [M6c.5f](../../plan/m6c.5f.md). ([ADR-0155](../../adr/0155-the-editors-design.md))
- **Rewinding,** in development builds, at [M7.6](../../plan/m7.6.md): the last seconds are kept; a
  person or an agent goes back, steps frame by frame, reads each value at each instant, then plays on. Stages 7–8 add live
  parameter replay and a one-button repro bundle (owner, 2026-12-30;
  [solo production](solo-production.md#game-feel-repro-capture-saves-post-launch-and-official-modules)).
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))
- **Play on a device,** at [Stage 9b](../../ROADMAP.md#stage-9b--content-production--011): in one action, the editor builds the
  game for a paired device, sends it, starts it and keeps driving it.
  ([ADR-0209](../../adr/0209-platforms-the-editor-and-agents.md))

## See also

- [What a change of file does to a running program](hot-reload.md): the tools told of changes by the system, at M6c.7
- [Who lets an agent in](https://github.com/Slime-Corp/uwui/blob/main/docs/rules/agent-rights.md): levels, passes, the mark
- [What the engine's systems promise](promises.md): a game's Rust code reloaded, its state kept
