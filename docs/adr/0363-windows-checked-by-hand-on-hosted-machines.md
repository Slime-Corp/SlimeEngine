# 0363. Windows checked by hand on hosted machines

- Status: Accepted; supersedes in part [0015](0015-platforms-and-ci.md) (where Windows is checked by
  hand)
- Date: 2026-12-25

## Context

[ADR-0015](0015-platforms-and-ci.md) checks by hand, in a Windows virtual machine on the owner's PC,
what CI cannot: windows, input, rendering on a real GPU, frame pacing. Each milestone added its
checks; they waited for the owner by the dozen, and the virtual machine that ran on 2026-12-24 very
probably crashed the PC, twice. On that day the owner asked for them to be made on GitHub's hosted
machines.

These have a desktop, a keyboard and a pointer that a program may drive, and Direct3D 12 on the
processor. [H1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines) made the checks
there, found faults that no test had, and says what those machines cannot tell.

## Decision

- **A check of Windows by hand is made on a hosted machine**, `windows-2025`, by the milestone that
  asks it, from a throwaway branch: the program driven by `SendInput` and UI Automation, each result
  read in a capture, a window's title, a trace or the log
  ([how](../../CONTRIBUTING.md#checking-windows-on-a-hosted-machine)).
- **What must hold from then on becomes a test** of CI's Windows jobs, each within 20 minutes.
- **What those machines cannot tell waits for the owner**, in [`PLAN.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/PLAN.md#checks-by-hand-waiting-for-the-owner),
  for a Windows PC: a real driver and speed, two displays, Windows 11 itself, Narrator's voice, a
  sleep, touch, a pen.
- **No virtual machine for Windows on the owner's PC**, but one that the owner starts for a named
  measure.

The rest of ADR-0015 stays in force.

## Alternatives considered

- **The virtual machine, as decided:** Windows 11, and the graphics card where it is lent, but on the
  owner's time, and at the price of the PC's crashes.
- **A Windows PC beside:** everything seen, touch and two displays included; a machine to buy and
  keep, which nothing asks yet.

## Consequences

- A hosted machine draws an image of the sample game's zone in tens of seconds: a check of the game
  says what happens, never how fast.
- Windows Server 2025 stands for Windows 11, whose shell it shares but for Win+V's panel and Game Bar.
- The branch, its log and its captures are public while they last.

## Validation and reconsideration

Made in H1. Reconsidered if GitHub's machines lose their desktop, or if a fault that they hid
reaches a person.
