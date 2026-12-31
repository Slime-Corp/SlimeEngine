# Crash reports and the hours of use

Concerns: `crates/slime-app/src/crashes.rs`, `crates/slime-app/src/crashes`, `crates/slime-app/src/kept_lines.rs`

What a program of the engine's keeps of a run that did not end well, how it tells of it, and how the hours without a crash are counted. What panics and what is
an error is on [the page of errors](errors.md). `slime_app::keep_crash_reports` gives the contract, and `crates/slime-app/src/crashes.rs` the files.

## The report

- **Every program that a person uses keeps them:** the editor's and the games', by one call at the start of `main`, whose value is held until `main` returns. An example or a tool does not.
- **What a report needs is on the disk before the crash.** A run writes its facts and its log as it goes, in a folder of its own that it holds by a lock; the folder is removed as the run
  ends well. A folder that no run holds is a run that did not end well, however it ended: killed, crashed in a driver, out of memory, the machine stopped. Refused: a mark
  told live by its process's number, which the system gives again.
- **A run that panics writes its report as it ends; the next start writes it for any other.** Checked by `crates/slime-app/tests/crashes.rs`, whose programs crash on purpose.
- **The panic hook writes what it knows of the panic and nothing that can panic,** since a panic there aborts the process. Nothing waits for the disk while the program
  runs, nor reaches the editor's journal or a level.
- **The next start says where the report is,** once: in the log, and, in the editor's window, in a notice that stays until the person closes it.
- **A run that a tool started and that ends without a word is not reported nor counted:** Play and the MCP server stop a program that no longer answers by killing it, and see how it ended.

## What leaves the machine

- **Nothing.** A tester reads a report and attaches it to an issue. Its first lines say so, and that the log's lines may name their files.
- **The person's home folder is written `~`, and a folder of their name `<user>`.** The report holds neither the command line nor the environment. On systems that have
  modes, the crash directory is the person's alone.
- **It is bounded:** the last 200 lines of the log, which a run keeps in 128 KiB, and its last 4 panics; the 20 newest reports are kept.

## The hours

- **A crash takes one hour from the hours of use:** the share without a crash, which [the quality bar](../../quality-bar.md) wants at 99.9 %, is one crash in 1,000 hours at most. The log says it at each start.
- **It is never told better than it is.** A run that ended without a word counts as a crash, and its time, unknown, is not counted; a crash is counted before its folder is removed. The hours are those that
  the program was open, the machine awake.
- **A file of hours that does not read, or of a later version, is left as it is,** and nothing is counted: it is never begun again from zero.
- **The editor's programs share one count,** as they share the budget; each game has its own.

## Not built yet

- **Nothing is sent but by the person's choice,** from version 0.14: [the page of errors](errors.md#not-built-yet) says how it is asked.
