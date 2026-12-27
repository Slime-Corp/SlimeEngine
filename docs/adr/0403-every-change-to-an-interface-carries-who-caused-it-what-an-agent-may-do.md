# 0403. Every change to an interface carries who caused it; what an agent may do

- Status: Accepted; supersedes in part
  [0319](0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)
  (what holds a secret, and how it is shown),
  [0382](0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md) (the person's
  Enter in a palette that an agent opened or searched) and
  [0386](0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md) (what the interface refuses an
  agent while a person types)
- Date: 2026-12-27

## Context

Agents drive interfaces beside a person; they are not trusted, the program and its widgets are. Signals
([ADR-0205](0205-signals-change-uwuis-interface.md)) put a gap between an act and what it changes: an agent's press
sets a signal, a dialog opens a frame later, and the person's next Enter confirms it. Widgets written outside uwui
([ADR-0401](0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
must be held to the rules without their authors thinking of it. In doubt, the less an agent may do, the better.

## Decision

The owner's decisions of 2026-12-27: a value stays an agent's until another writes it; in a palette the row alone
counts; the two holes below are accepted; no call takes a value as one's own; a type `Secret`, whose text the person
alone may show. The rest follows from the prototype, or for rule 8 from the design. What
[ADR-0377](0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md), ADR-0382 and
ADR-0386 ask of agents otherwise stands. The tree enforces each rule before a widget is called. A screen reader acts
for the person.

1. **Each change has a cause:** the person, the program itself, or an agent, from the most trusted to the least. What
   runs takes the least trusted cause of all that was written since anything last ran. What the program does in answer
   to nothing is the program's; so is what a task of the person's does once they have typed again. What a host builds
   outside any act takes the least trusted cause heard since the last frame.
2. **A value stays an agent's until someone else writes it.** What the program does of itself on it, however long
   after, is the agent's. What the program changes in place, a list, keeps the least trusted of its writers.
3. **What an agent caused takes no focus,** and nothing of it falls under the person's next key; an agent moves the
   focus only by asking it of an element. In a palette, one that an agent opened or searched too, the person's Enter
   is theirs if the active row is the one that they saw after their last key; else the agent's, which runs no action
   of the person's.
4. **An action is the person's unless its declaration opens it to agents.** A plain press stays open to agents, unless
   guarded.
5. **What is guarded is the person's alone,** with all below it and the layers that it opens.
6. **While a person types, an agent only scrolls in what is theirs,** the roots of their seat
   ([ADR-0404](0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md)): with one
   person, the window. An action that names no element, or that works on what the window shows, is refused while
   anyone types there. *Typing* is a composition under way, or a text that a widget says is not committed; Enter in a
   field ends it at once. A widget that takes characters and says nothing of a text under way keeps agents out five
   seconds after each, a first figure. Tab, or Enter on a button, is not typing.
7. **An agent acts on what it read.** Each answer carries a mark made of what was read; the request gives it back; if
   the element changed since, the action is refused. An element says what its value is *of*: the `x` of another entity
   is another value, though the number is the same. A value that moves by itself is declared not to count.
8. **A secret is held by a type of uwui's, `Secret`.** A clone shares the one text; it prints as a mask; its memory is
   wiped, as it grows too. The program reads the text by one explicit call. A widget draws its mask, of one character
   for each typed. **The person alone may show it,** by a button that no agent can press.
   - Shown or not, no agent reads it: it gets the role, no value, and may set none. An agent's capture does not hold
     it either: the text shown is drawn apart, as the person's roots are
     ([ADR-0336](0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)),
     or the capture is refused.
   - A screen reader reads the role and the mask, and may set it; the text itself only once the person shows it.
   - It is never copied nor cut, has no undo, and the host's questions about the text around its caret get nothing.
   - The program is given the `Secret`, never a plain text. No log holds the text of a key or of an input method.

**uwui ships tests for any widget's author:** each rule, by each way in, by the agent *and* by the person, since a
rule too wide breaks an interface as one too narrow does.

**An agent has no focus of its own:** it names the element on which it acts.

## Alternatives considered

- **What a person opens on an agent's text stays the agent's:** closes the two holes below, but in a program full of
  agents' texts, as Pluto, most dialogs would take no focus.
- **The mark forgotten once the value is shown:** no trouble for the honest, but a timer that reads it later has the
  person's Enter confirm it.
- **A call by which the program takes an agent's value as its own:** nothing asks it, and it launders. The press of
  *Keep* already makes the value the person's.
- **A secret never shown:** the strongest, but uwui shows it today, and a long key cannot be checked.
- **A secret by rule and tests alone:** an oversight stays possible.

## Consequences

- Carrying the cause costs nothing that a measure sees: 0.4 % of a frame at most.
- **Two holes stay,** each held by a test on the prototype: a view that the person opens on an agent's older text may
  open a dialog that takes the focus; a person who ticks one line of an agent's list makes the whole list theirs.
- **Two costs to the honest stay:** a task that once read an agent's value stays the agent's; what a binding copies in
  a frame where an agent wrote something else is the agent's. A cause for each entry of a list is left to ADR-0205's
  lists fed by key.
- What the program sends through a thread of its own, or its own store, loses the cause: a task or a channel of uwui's
  keeps it.
- Agents' protocol gains rule 7's mark
  ([ADR-0278](0278-families-versioned-by-major-and-minor-tools-speaking-several-majors.md)).

## Validation and reconsideration

Tried: rule 1 and what it guards, in each call that a widget gets, by an agent and by the person, which found ten ways
around it and two places where it was too wide, all closed; rules 2 to 6, each by tests of its own. Others may be
left. Rule 7 was tried below the protocol. Not tried: rule 8; the tests of uwui's own guarded layers, choice and color
well, on widgets written outside.
