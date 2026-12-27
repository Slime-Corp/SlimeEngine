# 0409. A lost device that does not come back at once is waited for in uwui's desktop host

- Status: Accepted; supersedes in part
  [0305](0305-uwuis-desktop-host-makes-its-device-and-surface-again-a-programs-images-made-again-from-their-source.md)
  (when a lost device is replaced)
- Date: 2026-12-27

## Context

uwui's desktop host replaces the GPU's device that it lost. ADR-0305 had it ask for another once, at once, and end
the run where none opened. A graphics driver that is updated or restarts leaves the machine without a GPU for some
seconds: every application on uwui open at that moment ended, whatever the person had in it. The review that closed
wgpu's removal ([ADR-0406](0406-wgpu-out-of-uwui-the-engine-keeps-the-half-that-draws-uwui-with-it.md)) found it. The
rule is older than that removal.

## Decision

**The host asks again after waits that double.** The first attempt comes at once, the next ones 1, 3, 7, 15, 31 and
63 seconds after the loss. The run then ends with `EXIT_HOST_FAILED` and the reason of the last attempt, the
application stopped.

**The program lives meanwhile.** Its windows draw nothing and rest, their last image left to the system: the host wakes for each attempt and for
nothing else of its own. It still takes the person's input and the program's requests, opens windows, and closes when
asked.

**A loss counts once,** however many attempts it takes. As before, three are replaced within five minutes, and the
fourth ends the run.

**Without a window that has a size, the host waits for none.** Nothing wakes it, and the attempts start again with the
next window.

**Which GPU draws is asked anew.** From the second attempt on, the host opens the graphics interface again, which then
sees the GPUs of that moment. As before, the processor never takes the place of a card.

**The rule is written once,** in the host's module `recovery`, for Vulkan, Direct3D 12 and Metal. The rest of ADR-0305
stands: a lost surface, an image drawn in part, a program's images, and that the tests lose a device and a surface
through the host's own doors.

## Alternatives considered

- **Attempts without an end.** No application would ever end for a lost GPU. But a machine whose card is gone for good
  would keep windows that never draw, and say nothing.
- **An event of the system's that tells a GPU arrived.** No wake for nothing. But each system has its own, none
  covers every loss, and the waits would still be needed: seven wakes in a minute cost less than that.
- **The processor draws meanwhile.** The windows would go on. But a 4K window drawn by the processor is slow enough to
  look broken, and going back to the card would be a second change of device.

## Consequences

- An application on uwui outlives a driver's restart of up to a minute. The person sees its windows still, then alive
  again.
- `Window::lose_device`, the tests' door, takes how many attempts fail.
- The waits are checked with attempts refused on purpose. A driver really updated was not tried, nor what a window
  shows meanwhile on Windows and macOS ([`debt.md`](../debt.md)).
- Where another GPU is there, as the one within a processor, the first attempt can already take it. The host does not
  come back to the first GPU by itself.
- The engine keeps its own rule ([ADR-0075](0075-recovering-from-a-lost-gpu-device.md)) until it draws through uwui's
  way.
