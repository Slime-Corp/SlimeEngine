# 0388. E1 cut in three, centred on what is wrong or impossible today, speed measured only

- Status: Accepted; supersedes in part
  [0294](0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md) (how
  E1 is cut, its prototype's base and cases)
- Date: 2026-12-26

## Context

[ADR-0294](0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md) gave
one milestone, E1, the whole contract of uwui's elements: a profile, a survey, a prototype on four
cases, then the decisions. [ADR-0354](0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md)
added five cases, and [ADR-0359](0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)
what Yuna asks: too much for one session. ADR-0294 said that another decision would be justified if
the profile showed that signals alone bring the editor's frame within budget, and that the public path
changes neither keys nor what the renderer is given.

E1a, on 2026-12-26, profiled the frame, surveyed the field and had a draft attacked:

- **Speed is not urgent.** The editor's window draws a changed value in about 0.3 ms of the processor,
  for a budget of 1.5, without signals. Two thirds of a large tree's frame go to texts that a clip
  hides whole, a fault that needs no contract
  ([uwui's measurements](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#one-value-of-the-inspector-changed-2026-12-26)).
  A modest machine and the GPU's cost were not measured.
- **The rest stands.** A person's typing still moves to another row, and a program still cannot write a
  widget. What others do proves one trait for both and rows kept while they have the focus; none says
  what a composition becomes when its row moves
  ([uwui's survey](https://github.com/Slime-Corp/uwui/blob/main/docs/survey-writing-an-application.md#11-what-an-element-is-a-programs-widget-an-items-identity-what-is-drawn-again)).
- **The draft's first trait did not hold** a text field, a list or a dock, and the prototype planned
  for it would not have shown it: its cases were a check box, a slider and a canvas.
- `m6d1c-bench`, whose signals the prototype was to start from, is older than agents, guards and input
  methods, which the questions need.

## Decision

The owner's decisions of 2026-12-26.

**E1 is cut in three sessions**, each ending on something that can be judged:

- **E1a:** the profile, the survey, a draft of the contract attacked,
  [`element-contract.md`](../element-contract.md), with the questions that the prototype answers.
- **E1b:** the prototype on the four first cases, the riskiest first: a text field written in another
  crate, then who caused a change carried through signals, then rows that reorder while a person types.
- **E1c:** the five other cases, what Yuna asks, then the contract's ADRs put to the owner.

**The prototype proves what is right and what is open to a program; speed is only measured.** It builds
nothing that keeps the drawing from one frame to the next. The contract must let that be added after
the 1.0 without a break, and E1b measures what it would save, on the GPU too.

**Its base is `main`,** the branch's signals brought onto it. It is still thrown away.

**Two faults of today's code are settled first,** in a small milestone of their own,
[U1](../stage-6d.md#u1--two-faults-of-uwui-settled-before-the-prototype): the guard that a layer
escapes, and the hidden texts, which would blur E1b's figures.

## Alternatives considered

- **The programme kept whole,** the drawing kept across frames built in the prototype too: figures on
  that gain now, but E1b past one session for a gain that the editor does not ask today.
- **E1 stopped, the contract designed in uwui's first stage from the draft:** uwui moves sooner, but
  M6d.10b cuts that stage without figures, and a fault of the contract is found once components stand
  on it. The attack on the draft found several within an hour.
- **The two faults left to uwui's first stage:** E1b starts at once, but measures a known fault, and a
  guard stays open.

## Consequences

- M6d.10a waits for U1 and two more sessions of track A.
- The part of ADR-0294 on what the display list keeps becomes a promise of the contract, not a
  mechanism that E1 designs.
- Bringing the signals onto `main` costs E1b its first hours: a trial merge met conflicts in uwui's
  tree, layout and painting.

## Validation and reconsideration

Checked: the profile, run twice; the draft's attack, whose claim on the guard was run as a test and
failed as it said. Not checked: that E1b fits one session. Its steps are ordered so that stopping after
any of them leaves an answer. Were the GPU's time or a modest laptop to show the window drawn whole
to be too dear, what the display list keeps comes back before the contract is frozen.
