# What agents see of an interface, and wait for

Concerns: `crates/uwui-agent/src/interface.rs`, `crates/uwui/src/agents.rs`, `crates/uwui/src/agents`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How an interface tells an agent, an AI that works through tools, what it shows; what the agent does in it; how it waits for a
change. The messages are in `uwui-agent` (`interface`), the answers in `uwui` (`uwui::agents`).

An interface is one tree of elements or several, each from its *root*. A *target* is where a root draws, most often a window. The
*host* is the code that owns the windows and runs the frames.

## What an element says

- **An interface says what it means.** Each element that a person reads or uses gives its role, its name, its value, its states, the
  actions that it takes now, where it shows and its path. Agents and [screen readers](accessibility.md) read the same. A box that only
  lays others out is left out. ([ADR-0132](../../adr/0132-the-engines-ui-framework.md),
  [ADR-0143](../../adr/0143-what-agents-see-of-the-interface.md))
- **It is made when an agent asks,** from the tree as its last frame laid it out, never from what was drawn: the day uwui keeps a
  drawing from one frame to the next, a reader loses nothing.
  ([ADR-0143](../../adr/0143-what-agents-see-of-the-interface.md),
  [ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))
- **Its role is one of uwui's own** (`Role`), under the names of AccessKit, the library that serves screen readers. Its kind gives it;
  its builder may give another. **Its name** is its builder's, or else a button's label or a text's own. A box given a name is a group.
  ([ADR-0143](../../adr/0143-what-agents-see-of-the-interface.md))
- **Its actions are those that it takes now:** none under a modal root, a dialog for instance. **Its bounds** are the part of it that
  shows, in pixels of its target; none where it is hidden whole.
  ([ADR-0143](../../adr/0143-what-agents-see-of-the-interface.md))
- **A path names an element from one frame to the next:** its root's key, then the keys down to it, `main/bar/open`; a key that is a
  number is written after `#`, `main/rows/#57`. So who adds a root gives it a key that says what it is. If an open root holds that key
  already, uwui adds a number, `menu-2`. A key that holds a `/`, or that is `#` and digits, cannot be read back from a path.
  ([ADR-0143](../../adr/0143-what-agents-see-of-the-interface.md),
  [ADR-0156](../../adr/0156-the-editors-window-and-its-operations.md))

## What an agent reads

- **Every element names its target.** A pixel is read on the target that the request names, or else on the active one, the last that
  took a key or a press.
  ([ADR-0259](../../adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md))
- **Elements are listed by [pages](agent-protocol.md),** in the order of the tree, the roots in the order that they were added: raising
  a panel changes nothing. A path too long for a page is cut, and then names no element: no agent acts on it.
  ([ADR-0260](../../adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md))
- **An element there from the first page to the last is listed once,** whatever comes or goes beside it, but in three cases, where its
  siblings may be skipped or listed twice, with all that they hold: siblings change their order; an element moves to another parent;
  the element where a page ended goes with the sibling after it.
  ([ADR-0263](../../adr/0263-the-cursor-of-elements-anchored-on-its-next-sibling-what-a-list-may-skip-the-slots-read.md))
- **A capture of an element is cut from the host's image:** uwui gives the target and the pixels that the element covers. uwui's own
  desktop host refuses captures until it reads its images back from the GPU.
  ([ADR-0259](../../adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md),
  [ADR-0321](../../adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md))
- **Where the code wrote an element's own style is a request of its own,** `interface/style`, so that lists stay small. It gives the
  place of each call, and each field that it set, with its state and the theme's token that it names, so that an agent changes the theme
  rather than the code; never the value. The place is as the compiler gave it: an absolute path for a crate outside the workspace, which
  may show a home folder. The repository's tests write relative ones alone.
  ([ADR-0259](../../adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md))

## What an agent does

- **An act reaches the interface as a person's input does,** by the same calls of `Ui`. One that the element does not take now is
  refused, and the refusal says what it takes. [An agent may do less than a person](../../adr/README.md#topics-without-a-page).
  ([ADR-0143](../../adr/0143-what-agents-see-of-the-interface.md))
- **A value is set as a person would set it:** the field's text replaced whole, in one edit that its undo takes back, then committed.
  A field that cannot have the focus now refuses it, and so does a field of numbers given a text that is no finite number. A screen
  reader sets one by the same call, `Ui::set_value`. ([ADR-0146](../../adr/0146-screen-readers.md))

## Waiting for a change

- **An agent follows an interface by [a request that waits](agent-protocol.md),** `interface/wait`: no event tells what changed. It is
  answered at once if its condition holds, else checked after each frame of its target, on what changed alone.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md),
  [ADR-0312](../../adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md))
- **Its condition is a role, a name and states,** present or absent; never actions, bounds or paths. When these alone change, as in a
  scroll, uwui tells the waits nothing: a condition that read them would need it to.
  ([ADR-0312](../../adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md))
- **A condition that nothing can match is refused,** since its absence would be met at once: a role or a state that uwui does not know,
  a state both asked and excluded, a target that the interface does not have.
  ([ADR-0314](../../adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md))
- **Each answer gives `after`, a handle of the elements that the agent has seen,** which the next wait takes to see each change once. A
  presence is then met by an element not seen yet, or by one seen that stops matching during the wait, then matches again; an absence,
  once none matches any more, after one did. Without `after`, a wait reads the interface as it stands.
  ([ADR-0314](../../adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md))
- **The program keeps nothing between two calls.** What comes and goes in between is missed. An element made again, a dialog opened a
  second time, is a new one.
  ([ADR-0314](../../adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md))

## What a host does

- **uwui answers for every host.** The host gives each request, the waits included, to `uwui::agents`, with the interface that answers
  it, and carries the reply.
  ([ADR-0259](../../adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md),
  [ADR-0314](../../adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md))
- **It checks a target's waits after its frame** (`Waits::check`), or after each point where the interface may be framed. While a change
  is not framed yet, uwui reads nothing: an element that its style will hide would read as shown.
  ([ADR-0314](../../adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md))
- **It [bounds the waits](agent-protocol.md), uwui does not.** It asks uwui first: one held past the bound is let go there at once
  (`Waits::cancel`), then answered `BUSY`. It lets the others go itself as their window closes and as its run ends, since uwui tells no
  target closed.
  ([ADR-0316](../../adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md))

## See also

- [What an agent's act may do beside a person](../../adr/README.md#topics-without-a-page), and [who lets an agent in](agent-rights.md): what no agent sees or
  presses
- [Fields and secrets](fields.md): a secret, whose text no agent reads nor sets
- [`uwui-mcp`](mcp.md): the tools that send these requests
