# 0329. The host's Windows job made reliable: a pool's release watched again, turns within a drag yield to input

- Status: Accepted; supersedes in part [0185](0185-rest-checked-in-ci.md) (what counts on
  Windows: a worker of Windows' thread pool that ends)
- Date: 2026-12-14

## Context

CI's `windows (host)` job runs `crates/uwui-desktop/tests/windows.rs` on GitHub's Windows runner,
presented by WARP, Direct3D 12 on the processor. From 2026-12-13 it failed at most of its runs, a
different test each time, the others passing; on 2026-12-14 it failed at each of its five runs on
`main`. The runner's image was the same at the runs that passed and those that failed, and so was
the code that Windows runs: the causes were in the tests and the layer, shown more often as tests
were added. The rest of a program is checked as [ADR-0185](0185-rest-checked-in-ci.md) says: in
10 s, none of its threads runs, starts or ends; no thread is excused.

Probes of six and ten runs of the job, their failures telling what lay around them, found three
causes, each tied to the runner's speed, which varies from one machine to the next: WARP drew 4 to
6 frames in 2 s on a slow runner, 11 to 14 on a fast one.

- **The touch keyboard.** Windows starts `TabTip.exe` a second after a first touch. It then asks
  the window in the foreground through UI Automation, which loads `uiautomationcore.dll`,
  `OLEACC.dll` and `tiptsf.dll` into the example and wakes its main thread and new threads of
  COM. On a fast runner the touch test ends soon enough that this falls within the rest of the
  next test, that of a window covered by others.
- **Windows' thread pool.** On a slow runner, a worker of Windows' thread pool, idle since earlier
  work of the drivers, ended by itself within the watch, nothing else running: the pool ends a
  worker that stayed idle for a while.
- **A drag that never moves.** Within Win32's modal loop of a move, the layer turns the host at each
  message of its windows, the vertical blank's message of its own threads among them. Windows reads
  posted messages before input. A turn longer than a refresh, as on a slow runner, ends with the
  next refresh's message already posted: the modal loop reads it, turns again, and never reads the
  mouse. A window dragged by its title did not move in 12 s while both windows drew 27 frames. A
  person on a slow machine would see the same.

## Decision

- **The touch test runs last, alone.** CI runs `windows.rs` without it, then it alone;
  `CONTRIBUTING.md` gives both commands. Windows' touch keyboard asking a program is the system's
  question, which a person's program answers too: not a fault of the program, but a wake that
  belongs to no other test.
- **A rest where only the pool released workers is watched again**, the owner's choice of
  2026-12-14, which supersedes ADR-0185 on Windows for what counts. The rule then in force there:
  a program is at rest when, in 10 s, none of its threads runs, starts or ends, every thread of
  the process counted, the drivers' and the system's too; a watch where nothing ran or started but
  threads that ended, each a worker of Windows' thread pool, is made again, three times at most,
  so that a whole watch where nothing at all runs, starts or ends is still asked. A worker of the
  pool is told by its start address, read on a worker that runs a callback of the test's own:
  `ntdll.dll` lies at one address in every process of a session. A thread whose start cannot be
  read is no worker of the pool.
- **A turn within a modal loop yields to input.** After a message of the window of messages, while a
  modal loop runs, a turn waits while input waits in the thread's queue (`GetQueueStatus`): it is
  put off to a timer of that window, whose `WM_TIMER` Windows makes only once the queue holds no
  input. The messages that Windows sends to a window as the modal loop moves it, read from the
  input, still turn the host at once, so that every window draws during a drag.
- **Failures tell what lay around them.** A rest that woke names each thread that ran or ended,
  with the module where it started, the modules loaded meanwhile and the foreground; a cursor that
  is not the one expected names the cursor shown and the window under it; a drag that moved
  nothing names the window under the title, the foreground, its thread's state, and whether the
  window moved later.
- **The drag test makes each step last 50 ms at least**, the example's `slow` command, longer than a
  refresh at 20 Hz and above, so that it fails on a fast runner too where turns do not yield.

## Alternatives considered

- **Raising the limits, skipping or retrying the tests.** Rejected: the drag was a fault of the
  layer, which retries would have hidden; the owner's rule forbids loosening a check unasked.
- **For the touch keyboard, waiting in the touch test for `TabTip.exe` to start and settle.**
  Rejected: it ties the test to a program of Windows' own, which another version names otherwise or
  starts later.
- **For the pool, settling longer before each watch**, past the pool's idle time. Rejected: that
  time is Windows' own and unmeasured, likely tens of seconds, at each of some ten watches of a run.
- **For the pool, leaving the rest as it was.** Rejected by the owner: the job stays intermittent.
- **For the drag, posting the blank's message only once a turn ends**, or timing the turns
  ourselves. Rejected: a turn longer than a refresh still finds a message posted by another thread,
  the deadline's or the cover's; yielding to input fixes every one at the place where they meet.
- **Yielding at every turn within a modal loop**, the window's own messages included. Rejected:
  during a drag the mouse moves at every read, and no window would draw until it stopped.

## Consequences

- The touch test depends on its place: run with the others, it may wake the next test's example.
  CI and `CONTRIBUTING.md` run it last.
- A rest check may take up to four watches, 40 s, where the pool releases workers.
- Within a modal loop, a turn that a message of the layer's own asks, the vertical blank's, a
  wake's, the deadline's or the cover's, waits while input waits, for a timer of 10 ms at least
  armed as the message comes, and for the input to be read; while input keeps coming, the window's
  moves turn the host instead.
- The figures of the probes are in [`measurements.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#w1-the-hosts-windows-job-made-reliable).

## Validation and reconsideration

Reconsider the touch test's place if Windows' touch keyboard stops asking the foreground window,
the pool's rule if a rest wakes through the pool's release more than three times in a row, and the
yield if a modal loop is found that leaves input in the queue, which would hold a window's frames
until it reads it.
