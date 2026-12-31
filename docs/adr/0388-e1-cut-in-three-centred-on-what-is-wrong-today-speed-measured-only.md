# 0388. E1 cut in three, centred on what is wrong or impossible today, speed measured only

- Status: Accepted; supersedes in part
  [0294](0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md) (how
  E1 is cut, its prototype's base and cases, what the display list keeps across frames)
- Date: 2026-12-26

## Context

[ADR-0294](0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md) gave
one milestone, E1, the whole contract of uwui's elements: a profile, a survey, a prototype on four
cases, then the decisions. uwui's design session of 2026-12-24
added five cases, and [ADR-0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)
what Yuna asks: too much for one session. ADR-0294 said that another decision would be justified if
the profile showed that signals alone bring the editor's frame within budget, and that the public path
changes neither keys nor what the renderer is given.

E1a, on 2026-12-26, profiled the frame, surveyed the field and had a draft attacked:

- **Speed is not urgent.** The editor's window draws a changed value well within its budget, without
  signals. Two thirds of a large tree's frame go to texts that a clip
  hides whole, a fault that needs no contract
  ([uwui's measurements](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#one-value-of-the-inspector-changed-2026-12-26)).
  A modest machine and the GPU's cost were not measured.
- **The rest stands.** A person's typing still moves to another row, and a program still cannot write a
  widget. What others do proves one trait for both and rows kept while they have the focus; none says
  what a composition becomes when its row moves
  ([uwui's survey](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/survey-writing-an-application.md#11-what-an-element-is-a-programs-widget-an-items-identity-what-is-drawn-again)).
- **The draft's first trait did not hold** a text field, a list or a dock, and none of the nine cases
  was a text field.
- `m6d1c-bench`, whose signals the prototype was to start from, knows neither guards, nor who caused an
  action, nor the questions that a host asks of a field, which the prototype needs.

## Decision

The owner's decisions of 2026-12-26.

**E1 is cut in three sessions**, each ending on something that can be judged:

- **E1a:** the profile, the survey, a draft of the contract attacked,
  [`element-contract.md`](https://github.com/Slime-Corp/SlimeEngine/blob/4f387c50d1d7e67ead5bc395082697c7dd124ea7/docs/element-contract.md), with the questions that the prototype answers.
- **E1b:** the prototype on four cases: rows that a person edits, reordered while others load; a canvas
  from another crate, used by a screen reader and an agent; a palette of commands, which owns a layer;
  one indicator moving on the editor's tree. Two trials come before them, the riskiest: a text field
  written in another crate, and who caused a change carried through signals.
- **E1c:** five cases: rows of any height with a selection beyond those built; one view shown twice; two
  roots, each with its gamepad and its focus; a group slanted and masked that moves and is clicked; a
  chip in a field's line while an input method composes. Then what Yuna asks, and the contract's ADRs put
  to the owner.

**The prototype proves what is right and what is open to a program; speed is only measured.**

**What the display list keeps across frames is a promise of the contract, not a mechanism that E1
designs.** The prototype builds nothing that keeps the drawing from one frame to the next. The contract
must let it be added after the 1.0 without a break; E1b measures what it would save, on the GPU too. The
meaning is computed from the tree, never from what was drawn.

**Its base is `main`,** the branch's signals brought onto it. It is still thrown away.

**Two faults of today's code are settled first,** in a small milestone of their own,
[U1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#u1--two-faults-of-uwui-settled-before-the-prototype): the guard that a layer
escapes, and the hidden texts, which would blur E1b's figures.

## Alternatives considered

- **The programme kept whole,** the drawing kept across frames built in the prototype too: figures on
  that gain now, but E1b past one session for a gain that the editor does not ask today.
- **E1 stopped, the contract designed in uwui's first stage from the draft:** uwui moves sooner, but
  M6d.10b cuts that stage without figures, and a fault of the contract is found once components stand
  on it. The attack on the draft found several.
- **The two faults left to uwui's first stage:** E1b starts at once, but measures a known fault, and a
  guard stays open.

## Consequences

- M6d.10a waits for U1 and two more sessions of track A.
- Bringing the signals onto `main` costs E1b its first hours: a trial merge met conflicts in uwui's
  tree, layout and painting.

## Validation and reconsideration

Checked: the profile, run twice; the draft's attack, whose claim on the guard was run as a test and
failed as it said. Not checked: that E1b fits one session. Its steps are ordered so that stopping after
any of them leaves an answer. Were the GPU's time or a modest laptop to show the window drawn whole
to be too dear, what the display list keeps comes back before the contract is frozen.
