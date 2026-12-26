# The element's contract, a draft

What an element of uwui is, for uwui's own widgets and for a program's alike. This is E1's draft
([ADR-0294](adr/0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md),
[its milestones](stage-6d.md#e1--the-elements-contract)). **Nothing here is decided nor built.** E1a
wrote it and had it attacked; E1b and E1c correct it by what the prototype shows; E1c puts it to the
owner. Its decisions then go into ADRs, and this file is deleted.

Read first [uwui's README](../crates/uwui/README.md), for what the tree does today, and what others
do, in [uwui's survey](https://github.com/Slime-Corp/uwui/blob/main/docs/survey-writing-an-application.md#11-what-an-element-is-a-programs-widget-an-items-identity-what-is-drawn-again).
Each part says what is proposed, what else was weighed, and what the prototype must answer, *Q1* to
*Q16*, gathered [at the end](#what-the-prototype-must-answer).

Words used here:

- An **element** is a node of the tree: a key, a style, children, a box once laid out.
- A **composed widget** is a function that puts elements together, with signals of its own: a choice
  with its list, a dock, a palette of commands.
- A **behaviour** is code that measures, draws or takes input for one element: a field's text, a knob,
  a terminal. It has no children, but for one that asks for *rows* ([part 1](#1-who-may-write-a-widget-and-how)).
- The **description** is what the program gives a behaviour; its **state** is what the tree keeps for
  it between frames, such as a caret.
- The **meaning** of an element is what screen readers and agents read of it: role, name, value,
  actions.
- The **cause** of a change is who made it: the person, an agent, or the program itself.
- A **held** row stays in the tree though it no longer shows, because a person is busy in it.

## What the measures say

The figures are in
[uwui's measurements](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#one-value-of-the-inspector-changed-2026-12-26).

- The editor's real window is well within its budget after one value changed, without signals. Speed
  there is no reason for a new contract.
- On a large tree, two thirds of the time go to texts that a panel hides whole. Leaving them out
  needs no contract: it is [a debt](debt.md) of its own.

So the contract is justified by what is wrong or impossible today: a person's typing that moves to
another row, a program that cannot add a widget, a drawing that no screen reader reads. It must
leave room for less work a frame, and build none of it now.

## 1. Who may write a widget, and how

**Most widgets are composed.** They need no trait. Any element may declare what only uwui's kinds
have today:

- that it takes the focus, or a press; keys that it sees before the child that has the focus;
- its role, name, value and actions; the row that is active in it, as a palette's list under its field;
- a layer that it owns ([part 6](#6-layers)).

What the widget's parts share, a choice's option for its button and its list, is a signal of the
widget's scope. `Kind` then closes on four: a box, a text, an image, a behaviour.

**A behaviour is a trait,** the same for uwui's field and for a program's terminal, all of it public:

```rust
pub trait Behaviour: 'static {
    type State: 'static;
    /// Its name, its styles, its actions, and which of the traits below it has.
    const KIND: &'static KindSpec;

    /// The first state, made from the description.
    fn mount(&self, cx: &mut MountCx) -> Self::State;
    /// The program changed the description.
    fn given(&self, state: &mut Self::State, cx: &mut GivenCx);
    /// Its size, with a baseline.
    fn measure(&self, state: &Self::State, room: Room, cx: &mut MeasureCx) -> Measured;
    /// Its box is known: a field scrolls to show its caret.
    fn laid_out(&self, state: &mut Self::State, size: Size, cx: &mut LaidCx);
    /// What it draws, from (0, 0) in its own box. Changes nothing.
    fn draw(&self, state: &Self::State, cx: &mut DrawCx);
    /// What a person's input does.
    fn input(&self, state: &mut Self::State, event: &Event, cx: &mut InputCx) -> Handled;
    /// What it means. Changes nothing, and never depends on what was drawn.
    fn meaning(&self, state: &Self::State, cx: &mut MeaningCx);
    /// One of its actions, asked by a key, a screen reader or an agent.
    fn act(&self, state: &mut Self::State, act: &Act, cx: &mut ActCx) -> Result<(), Refused>;
}
```

- The signatures are a sketch: E1b first makes them compile, alone. After 1.0 a method with a default
  can be added; a signature cannot change.
- **More is asked by traits apart**, which `KIND` names: *text*, to answer an input method at once,
  even in the middle of a key (the text around the caret, the caret's box); *rows*, to ask for
  children that are missing and to place them, for a virtual list or a graph of nodes; later, a tree
  of meaning that comes from elsewhere, for a web page
  ([ADR-0355](adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md)).
- **An event reaches the program once the call has ended,** never within it: a handler may then change
  the behaviour that spoke.
- **A behaviour asks to be woken at a time**, for a caret that blinks. It never asks for frames without
  end.
- It reaches no other element, and never wgpu.

**Weighed.** *Every widget on one large trait*, as Masonry and Iced: one idea, but a dock or a choice
acts on its siblings and its layer, which such a trait gives badly. Most of uwui's 29 kinds are so: the
split and its splitter, the list, tabs, menus, sections, segments, the choice, the color well.
*Composition alone*, a surface declaring its actions: the least to freeze, but no caret, no drag and
no input method outside uwui, which
[ADR-0283](adr/0283-uwuis-widgets-and-a-programs-on-one-public-path.md) asks and which a terminal
needs.

*Q1*: does a text field written outside uwui do all that uwui's does? *Q2*: which of uwui's kinds become
composed widgets, and what does moving them cost?

## 2. What an agent may do

Agents are not trusted; the program and its widgets are. The rules protect the person from an agent,
and an honest widget from its author's oversights. In doubt, the less an agent may do, the better.
What `main` enforces today is kept whole, its tests given as a kit that any widget's author runs. The
tree enforces each rule before a widget is called, and nothing is written before the check.

1. **Every change carries who caused it**, through signals too. An agent presses *Share…*; its handler
   sets a signal; a dialog opens at the next frame. That dialog is the agent's: it takes no focus, and
   nothing of it falls under the person's next key. A binding, a task or a timer woken by several
   causes takes the least trusted. *The program itself* becomes a cause, beside the person and an
   agent.
2. **An action is the person's unless its declaration says that agents may run it.** The refusal says
   why. A screen reader acts for the person.
3. **What is guarded is the person's alone**, `Element::guarded`, with all below it *and the layers that
   it opens*. Today a layer escapes ([#86](https://github.com/Slime-Corp/SlimeEngine/issues/86)).
4. **While a person types, an agent only scrolls that window.** The tree judges it, not the widget: a
   composition under way, text that a widget says is not committed, or a character typed in the last
   five seconds, a first figure to try. A widget can only make this longer. So a terminal, which commits each key at once,
   cannot escape the rule by omission, nor keep agents out for ever.
5. **A secret is lent to the drawing as its mask alone**, given to no agent, and never copied.
6. **An agent acts on what it read.** Each answer carries a version, which the request gives back; if
   the element has changed since, the action is refused and the agent reads again. An element says
   what its value is *of*: the `x` of another entity is another value, though the number is the same.
   A value that moves by itself, a song's position, is declared not to count. The agents' protocol
   changes for it.

What a prompt greys for its first half second is then any element that takes a press, not uwui's
buttons alone. An agent has no focus of its own, which the attack on this draft proposed: it names the
element on which it acts, and that is enough.

*Q3*: does each rule hold in a widget written in good faith outside uwui? *Q4*: how is the cause carried
through signals, and at what cost?

## 3. Kinds, parts and styles declared outside uwui

- A crate declares its behaviours in a list, as tokens today, their names with the crate's prefix,
  `mixer.knob` ([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)). The
  same kind declared twice is accepted; two kinds of one name are an error at the start.
- **Styles of its own are typed properties**, a knob's sweep, declared as
  [tokens are](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md) and set by the same rules
  as uwui's.
- **What a behaviour draws is its default part.** A theme that gives other parts
  ([ADR-0222](adr/0222-what-a-theme-is.md)) replaces that drawing, never adds to it. A part may be a
  widget with an input of its own, where ADR-0222 has it.
- States beside ADR-0222's seven are declared the same way, and a sheet that names what does not exist
  is refused.
- uwui's derives work in any crate.
- A text shown is a message or a literal
  ([ADR-0284](adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md)), and
  each event of a pointer names its pointer
  ([ADR-0285](adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md)),
  here as elsewhere.

*Q5*: does a sheet style a foreign knob's own property and parts as it does a slider's?

**A thing drawn by the thousand is an element first.** A timeline's clips are children, those in view
alone. *Weighed*: *items*, drawn by one behaviour and given to screen readers with a key and a box, as
Makepad and Flutter have them. They would be a second identity, a second focus and a second guard. They
can be added after 1.0 without a break, if figures ask for them. *Q6*: from how many clips in view do
elements miss the budget?

## 4. What keeps an element itself

**A key names what is shown, not its place.** State follows it: scroll, selection, caret, undo,
composition, focus. The key is that of the *entry*: a song twice in a playlist is two entries.

- **A row where a person is busy is held**, though it scrolled away: it has the focus, or a drag.
  Leaving a field commits it, as [ADR-0145](adr/0145-text-edited.md) says, so there is at most one
  such row for each focus and each drag.
- **It is held even if its item leaves the data**, removed by a sync or filtered out by its own new
  name, until the person is done. What it then commits says that the item is gone. When the person
  removes the item, it goes at once.
- **A key pressed while the held row is out of view brings it back.** Enter or Space does only that:
  nobody presses a button that they do not see.
- **The input method is told**: the caret's new box after a move, a box at the list's edge while the row
  is out of view, the end of a composition before its text is replaced.
- **Other rows that leave drop their state.** What must last is the program's.
- **An entry that changes its key**, a task that a server has just numbered, says so:
  `rekey(old, new)`.
- **Two equal keys do not panic**, as they do today. The second is shown under its key and its rank,
  and a message says so in every build, naming the list and the key. The rank of a row that a person is
  busy in never changes.
- **No element moves with its state from one parent to another.** A debt.

**A field given another text while a person types in it.** Today the program's text wins, and what was
typed is lost. *Proposed*, by the cause of [part 2](#2-what-an-agent-may-do):

- a text that answers the person's own act applies at once: a message sent by Ctrl+Enter leaves its
  field empty;
- a text that comes from elsewhere, a sync or an agent, waits until the person commits or gives up,
  and the program is told that one waits.

*Weighed*: the program always wins, simple, but a sync eats a sentence. The owner decides, in E1c.

*Q7*: does one rule of holding cover all of these? *Q8*: what does a person's composition become in each?

## 5. What changes, and what a frame does again

**The tree knows what each call read.** `measure`, `draw` and `meaning` reach the world only through
their context, the part in view, the clock, a signal, which writes down what was read. What was read
changed: that call is made again, and no other. A state lent to be changed counts as changed. Nobody
declares anything, so nobody forgets.

- A measure made again goes up to the parent only if the size changed.
- An element that moves keeps what it drew; edges snap to the pixels after the move, not before.
- A live value ([ADR-0205](adr/0205-signals-change-uwuis-interface.md)) is read once a frame, whoever
  asks. Its meaning follows it four times a second at most, a first figure to try.
- **Meaning is computed from the tree**, never from what was drawn, and kept until something that it
  read changes. GPUI's cache of the drawing took it away, and is now turned off while a screen reader
  reads.
- A check, on in tests, makes everything again beside each frame and compares the picture and the
  meaning. It also counts the calls made again though nothing that they read had changed.

**What a frame leaves out** can then grow without a change of the contract: what a clip hides whole,
first, the debt above; later, the walk over unchanged branches, the part of the list that each element
gave, the area of the screen that did not change. E1 builds none of the last three. *Q9*: what would each
save, on the processor and on the GPU, a modest machine included?

## 6. Layers

A menu or a palette is declared as a child of the element that opens it: *this layer is open, beside
this box, with this content*.

- It closes with its owner, and its state is found again through it.
- **Escape and a press outside close it**, unless its owner declares that it asks first. No forgotten
  handler traps a person.
- It gives the focus back to what had it, else to its owner; a focus that the person moved meanwhile
  stays.
- It keeps its meaning as long as it shows, even if its owner scrolled out of view.
- Its guard is its owner's, and its cause that of the change that opened it. A palette that an agent
  searched knows it by the same way.

*Q10*: does a palette of commands from another crate need more?

## 7. The harder shapes

- **Rows of any height, a selection beyond the rows built.** The selection is a set of keys, beside the
  rows. Heights are estimated, then corrected without moving what the person looks at. *Q11.*
- **One view shown twice.** Each has its state, by its own path. *Q12.*
- **Two persons before one screen**, which E1's card asks. Each event names its *seat*, a keyboard, a pointer or a gamepad;
  a root is given to one, which has its own focus. A program with one seat sees nothing of it. *Q13.*
- **A group slanted and clipped by a shape.** A behaviour gets the pointer in its own coordinates; what
  is outside the shape takes no press. A mask that only fades stops nothing, as on the web. Screen
  readers get the straight box around. *Q14.*
- **An element in a line of text.** It stands in the text as one character, U+FFFC: the caret steps over
  it, erasing takes it whole, an input method sees one character. *Q15.*

## 8. When something goes wrong

- **A signal whose scope is gone.** `get` panics, naming the signal, where it was made and where it was
  read; `try_get` gives none; a late write is dropped with a message, since a task may end after its
  view. *Weighed*: the last value, which hides the fault.
- **A panic in a widget.** The host catches it, not uwui
  ([ADR-0359](adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)).
  The `Ui` is then only dropped. uwui drops each state within a catch of its own: one that panics again
  is leaked and told to the host, the others go. ADR-0359 asks less, and leaks all that is left. Fonts and themes, which several interfaces share, are replaced whole.
- **The renderer made again**: the `Ui` holds nothing of the GPU's.
- **An interactive box that moves, comes or goes** is told to the host at each frame.
- **A `Ui` stays on the thread that made it.** Said now, since a promise of the contrary cannot be added
  after 1.0.

*Q16*: does each of these hold, the panic thrown at each call in turn?

## 9. What becomes of `Ui::build`

It stays public until uwui's first stage ends, so that the editor moves panel by panel, then becomes
private before the 1.0. *Weighed*: kept for ever, two ways to do one thing; removed at once, the whole
editor written again in one go.

## What the prototype must answer

**Its base** is `main`, onto which the signals of the branch `m6d1c-bench` are brought. The branch knows
neither guards, nor who caused an action, nor the questions that a host asks of a field, which the
prototype needs.

A *private door* is an access that uwui's public API does not give. At every step:

- the picture and the meaning are the same with the check of [part 5](#5-what-changes-and-what-a-frame-does-again)
  on, which counts no call made for nothing;
- the frame, the elements drawn, the items sent and the allocations are written down.

### E1b: the four first cases, in this order

The card's four cases are steps 4 to 7. Steps 1 to 3 try first what they stand on. Each step can end E1b
with a result worth having.

| Step | Questions | Holds if |
|---|---|---|
| 1. The trait compiles, alone, with a field, a list and a knob written on it | Q1 | Each call that they make of the contexts is written, no body needed: a caret's box, a selection dragged, a copy, an input method's question in the middle of a key, a row that is missing. No private door |
| 2. A text field in another crate. The contexts write down what is read, from here on | Q1 | It passes the tests that `main` has of its own field (below) |
| 3. The cause carried through signals | Q3, Q4 | A dialog opened by an agent's press, through a signal, a task and a timer, puts nothing under the person's next key; one test for each rule of part 2, failing once the rule is taken out; a frame where 1,000 labels change by signals costs 5 % more at most than without causes |
| 4. Rows that a person edits, reordered while others load | Q7, Q8 | While the person types, then composes, a row is moved by one, sent across the list's edge, removed by a sync and by the person, doubled, filtered out by its new name, numbered by a server: text, caret, undo and composition stay with the entry. Its field is given a text by the person's own act, which applies, and by a sync, which waits |
| 5. A canvas from another crate: a timeline whose clips are elements, and a knob | Q3, Q5, Q6 | A screen reader's tree and an agent's request reach a clip's action; a sheet sets the knob's own property and replaces its part; the frame with 100 to 5,000 clips in view, still, then with all of them changed |
| 6. A palette of commands from another crate | Q10 | One test for each rule of part 6; the arrows move the list while the field has the focus |
| 7. One indicator that moves on the editor's tree | Q9 | One element drawn a frame, what is sent bounded by what shows, that number written. For each thing that a frame could leave out, the time that it takes today; the GPU's time and power at 240 Hz, the window drawn whole, then only the indicator's area |

**Step 2's tests** are `crates/uwui/tests/field.rs`, `questions.rs` and `clipboard.rs`, and
`crates/uwui/src/tree/guard_tests.rs`. They build uwui's field and read it by `Ui::field_text`, which
answers nothing for another element: in the prototype, it asks the behaviour's *text* trait, so that the
same tests run on the foreign field. The last file is inside uwui's crate: its cases are copied out, and
one that the public API cannot write is a finding.

**Step 7's figures.** The GPU's are taken at the clock `profile_peak`, which the owner sets
([ADR-0358](adr/0358-a-calibration-at-profile-peak-each-benchmark-at-the-commit-that-recorded-it.md)).
E1b leaves a command to run by hand on uwui's lowest machine, the owner's modest laptop; until then, the
ADRs say that it was not measured.

**The trait falls** if step 1 or 2 needs a private door. **The rules fall** if step 3 cannot carry the
cause, or costs more than its 5 %. Either stops E1b, and the owner is told.

### E1c: the five others, then Yuna, then the decisions

| Case | Questions | Holds if |
|---|---|---|
| Rows of any height, a selection beyond those built | Q11 | What the person looks at does not move by a pixel while heights above are corrected; 100,000 rows selected without building them |
| One view shown twice | Q12 | Each state apart; a layer opened by one belongs to it |
| Two roots, two gamepads | Q13 | Neither focus moves by the other's input; what an agent's move of the focus means is said |
| A group slanted and clipped that moves | Q14 | A press lands where it shows, at ten angles; the box given contains the shape |
| An element in a line while an input method composes | Q15 | The composition's place is right on both sides; erasing takes the element whole |
| Yuna | Q16 | A panic thrown at each call of a widget in turn, its state's drop included, the `Ui` dropped, another drawing the same picture with the same fonts; the renderer made again, the same bytes; every move of an interactive box told |
| What moving uwui's kinds costs | Q2 | A check box and a choice moved, their lines counted; a frame where 1,000 of them change, before and after |

**Decided without a case of their own,** the owner choosing in E1c: a field given another text
([part 4](#4-what-keeps-an-element-itself)), which step 4 tries; a signal read once its scope is gone
([part 8](#8-when-something-goes-wrong)), which the branch's signals already do; how long `Ui::build`
stays public ([part 9](#9-what-becomes-of-uibuild)).
