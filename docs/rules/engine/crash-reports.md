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
- **A crash that is no panic is caught in the program itself (owner, 2027-01-01),** as it touches memory that it may not or as a library aborts: a few lines of `unsafe` that Linux calls at the signals of a
  crash, and Windows at an exception that nothing handles, write what and where in files opened as the run started; the next start makes the report of them. Nothing runs before the crash. Refused: a second program that watches the
  first, which costs memory and a start to each run; a library that writes a copy of the memory, which no person can read before giving it.
- **What runs in a crashed program takes no lock, allocates nothing and cannot panic,** since another thread may hold the allocator's lock. Then the program ends as it would have: Rust still tells of a stack that
  overflowed, and the system keeps its own report.
- **A place is the name of a module's file and an offset in it,** never a path. With the same build, `addr2line` names it on Linux, and a debugger on Windows. The piece of the stack from which the calls are read stays in the run's folder, which the next start
  removes: the report never holds it.
- **What escapes is told without its cause:** a program killed, for lack of memory too, a machine that stopped, and on Windows a *fast fail*, by which Rust's abort ends the program there and of which Windows tells no
  one in it.
- **The panic hook writes what it knows of the panic and nothing that can panic,** since a panic there aborts the process. Nothing waits for the disk while the program
  runs, nor reaches the editor's journal or a level.
- **A report that cannot be written waits:** the run's folder stays, neither told as written nor counted, until a start writes it.
- **The next start says where the report is,** once: in the log, and, in the editor's window, in a notice that stays until the person closes it.
- **A run that a tool started and that ends without a word is not reported nor counted:** Play and the MCP server stop a program that no longer answers by killing it, and see how it ended. One that crashed by itself is. A tool's own start leaves
  the person's crashes to the person's next one, which shows them.

## What leaves the machine

- **Nothing.** A tester reads a report and attaches it to an issue. Its first lines say so, and that the log's lines may name their files.
- **The person's home folder is written `~`,** by where a link leads too, **and a folder of their name `<user>`.** The report holds neither the command line nor the environment. On systems that have
  modes, the crash directory is the person's alone.
- **It is bounded:** the last 200 lines of the log, which a run keeps in 128 KiB, and its last 4 panics; the 20 reports last written are kept.

## The hours

- **A crash takes one hour from the hours of use:** the share without a crash, which [the quality bar](../../quality-bar.md) wants at 99.9 %, is one crash in 1,000 hours at most. The log says it at each start.
- **It is never told better than it is.** A run that ended without a word counts as a crash, and its time, unknown, is not counted; a crash is counted before its folder is removed, and one whose report waits to be written once it is. The hours are those that
  the program was open, the machine awake.
- **A file of hours that does not read, or of a later version, is left as it is,** and nothing is counted: it is never begun again from zero.
- **A run that ends by an error that it tells is no crash (owner, 2027-01-01),** as when the GPU is lost for good: it told the person why. Refused: counting each end that the person did not ask for.
- **The hours of a run that a tool started are not counted,** an agent's being no person's use and Play's trials; its crash is.
  Agents that crash may so make the share worse than the person knew it, never better.
- **The editor's programs share one count,** as they share the budget; each game has its own.

## Not built yet

- **Nothing is sent but by the person's choice,** from version 0.14: [the page of errors](errors.md#not-built-yet) says how it is asked.
