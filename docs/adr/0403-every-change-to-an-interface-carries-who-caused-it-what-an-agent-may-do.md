# 0403. Every change to an interface carries who caused it; what an agent may do

- Status: Accepted; supersedes in part
  [0319](0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)
  (what holds a secret, and how it is shown)
- Date: 2026-12-27

## Context

Agents drive interfaces beside a person; they are not trusted, the program and its widgets are. Signals
([ADR-0205](0205-signals-change-uwuis-interface.md)) put a gap between an act and what it changes: an agent's press sets a
signal, a dialog opens a frame later, and the person's next Enter confirms it. Widgets written outside uwui
([ADR-0401](0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md)) must be held
to the rules without their authors thinking of it. In doubt, the less an agent may do, the better.

## Decision

The owner's decisions of 2026-12-27: how long a value stays an agent's, and secrets. The rest follows from the prototype. What
[ADR-0377](0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md) and the ADRs before it ask of agents stands.
The tree enforces each rule before a widget is called.

1. **Each change has a cause:** the person, the program itself, or an agent, from the most trusted to the least. What runs takes the least
   trusted cause of all that was written since anything last ran. What the program does in answer to nothing is the program's; so is
   what a task of the person's does once they have typed again. What a host builds outside any act takes
   the least trusted cause heard since the last frame.
2. **A value stays an agent's until someone else writes it.** What the program does of itself on it, however long after, is the
   agent's. What the program changes in place, a list, keeps the least trusted of its writers.
3. **What an agent caused takes no focus,** and nothing of it falls under the person's next key. In a palette, the person's Enter is
   theirs if the active row is the one that they saw after their last key; else the agent's.
4. **An action is the person's unless its declaration opens it to agents.** A plain press stays open to agents, unless guarded.
5. **What is guarded is the person's alone,** with all below it and the layers that it opens.
6. **While a person types, an agent only scrolls that window.** A widget that takes characters and says nothing of a text under way keeps
   agents out five seconds after each, a first figure.
7. **An agent acts on what it read.** Each answer carries a mark made of what was read; the request gives it back; if the element changed since,
   the action is refused. A value that moves by itself is declared not to count.
8. **A secret is held by a type of uwui's, `Secret`.** A clone shares the one text; it prints as a mask; its memory is wiped, as it grows too.
   The program reads the text by one explicit call. A widget draws its mask. **The person alone may show it,** by a button that no
   agent can press; shown or not, no agent reads it, and it is never copied.

**uwui ships tests for any widget's author:** each rule, by each way in, by the agent *and* by the person, since a rule too wide
breaks an interface as one too narrow does.

**An agent has no focus of its own:** it names the element on which it acts.

## Alternatives considered

- **What a person opens on an agent's text stays the agent's:** closes the two holes below, but in a program full of agents' texts, as
  Pluto, most dialogs would take no focus.
- **The mark forgotten once the value is shown:** no trouble for the honest, but a timer that reads it later has the person's Enter confirm it.
- **A call by which the program takes an agent's value as its own:** nothing asks it, and it launders. The press of *Keep* already makes
  the value the person's.
- **A secret never shown:** the strongest, but uwui shows it today, and a long key cannot be checked.
- **A secret by rule and tests alone:** an oversight stays possible.

## Consequences

- Carrying the cause costs nothing that a measure sees: 0.4 % of a frame at most.
- **Two holes stay,** each held by a test on the prototype: a view that the person opens on an agent's older text may open a dialog that
  takes the focus; a person who ticks one line of an agent's list makes the whole list theirs.
- **Two costs to the honest stay:** a task that once read an agent's value stays the agent's; what a binding copies in a frame where an
  agent wrote something else is the agent's. A cause for each entry of a list is left to ADR-0205's lists fed by key.
- What the program sends through a thread of its own, or its own store, loses the cause: a task or a channel of uwui's keeps it.
- Agents' protocol gains rule 7's mark ([ADR-0278](0278-families-versioned-by-major-and-minor-tools-speaking-several-majors.md)).

## Validation and reconsideration

Tried: rules 1 to 6, in each call that a widget gets, by an agent and by the person; twelve ways around them were found so, and closed.
Others may be left. Rule 7 was tried below the protocol. Rule 8 was not tried.
