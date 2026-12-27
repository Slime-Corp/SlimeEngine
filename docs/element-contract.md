# The element's contract, a draft

What an element of uwui is, for uwui's own widgets and for a program's alike. This is E1's draft
([ADR-0294](adr/0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md),
[its milestones](stage-6d.md#e1--the-elements-contract)). **Nothing here is decided nor built on
`main`.** E1a wrote it and had it attacked. E1b tried parts 1 to 6 on a prototype, E1c parts 7 and 8, and each
corrected them by what it showed. The owner then decides; the decisions go into ADRs, and this file is deleted.

The prototype is the branch `e1c-prototype`, which goes on from `e1b-prototype`, both thrown away with this file: the trait in
`crates/uwui/src/behaviour.rs`, the signals in `signals.rs`, the widgets written outside uwui, with their
tests, in `crates/uwui-e1-widgets`.

Read first [uwui's README](../crates/uwui/README.md), for what the tree does today, and what others
do, in [uwui's survey](https://github.com/Slime-Corp/uwui/blob/main/docs/survey-writing-an-application.md#11-what-an-element-is-a-programs-widget-an-items-identity-what-is-drawn-again).
Each part says what is proposed, what else was weighed, what the prototype showed, and its questions,
*Q1* to *Q16*, whose answers and proofs are gathered [at the end](#what-the-prototype-answered).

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
  needed no contract: [U1](stage-6d.md#u1--two-faults-of-uwui-settled-before-the-prototype) did it.

So the contract is justified by what is wrong or impossible today: a person's typing that moves to
another row, a program that cannot add a widget, a drawing that no screen reader reads. It must
leave room for less work a frame, and build none of it now.

## 1. Who may write a widget, and how

**Most widgets are composed.** They need no trait: a function puts elements together, and what its parts
share, a choice's option for its button and its list, is a signal of its scope. Any element may declare
what only uwui's kinds have today:

- that it takes the focus, or a press; its role, name, value and actions;
- **the keys that it claims** before the child that has the focus, as a palette's arrows over its field.
  It gets none while an input method composes. They are told to it as an action, with who caused it;
- **the row that is active in it**, as a palette's list under its field: read by screen readers, drawn as
  selected, scrolled into view once laid out;
- a layer that it opens ([part 6](#6-layers)).

The keys, the active row and the layer were tried; the first point, on an element that is no
behaviour, was not. `Kind` then closes on four: a box, a text, an image, a behaviour.

**A behaviour is a trait,** the same for uwui's field and for a program's terminal, all of it public.
This is the one that compiled, and on which a button, a field, a list, a timeline and a knob were written:

```rust
/// The value is the description, given at each build.
pub trait Behaviour: Clone + PartialEq + Debug + 'static {
    type State: 'static;
    /// Its name, whether it takes the focus, a press or the wheel, its actions, its own properties and
    /// parts, and which of the traits below it has.
    const KIND: &'static KindSpec;

    /// The first state, made from the description.
    fn mount(&self, cx: &mut MountCx) -> Self::State;
    /// The program gave the description, at each build, changed or not.
    fn given(&self, state: &mut Lent<Self::State>, cx: &mut GivenCx) {}
    /// The size of its content, with a baseline.
    fn measure(&self, state: &Self::State, room: Room, cx: &mut MeasureCx) -> Measured { .. }
    /// Its box is known, or what this call read changed: a field scrolls to show its caret.
    fn laid_out(&self, state: &mut Lent<Self::State>, cx: &mut LaidCx) {}
    /// What it draws, from (0, 0) in its own box. Changes nothing.
    fn draw(&self, state: &Self::State, cx: &mut DrawCx);
    /// What a person's input does.
    fn input(&self, state: &mut Lent<Self::State>, event: &Event, cx: &mut InputCx) -> Handled { .. }
    /// The pointer's shape there.
    fn cursor(&self, state: &Self::State, at: [f32; 2], cx: &mut MeaningCx) -> CursorShape { .. }
    /// What it means. Changes nothing, and never depends on what was drawn.
    fn meaning(&self, state: &Self::State, cx: &mut MeaningCx);
    /// One of its actions, asked by a key, a screen reader or an agent.
    fn act(&self, state: &mut Lent<Self::State>, act: &Act, cx: &mut ActCx) -> Result<(), Refused> { .. }
    /// It leaves the tree: what was typed and not committed is told a last time.
    fn unmount(&self, state: &mut Lent<Self::State>, cx: &mut ActCx) {}
}
```

- Only `mount`, `draw` and `meaning` have no default. After 1.0 a method with a default can be added; a
  signature cannot change.
- **`given` is called at each build,** not only when the description changed: a program that gives a
  switch *off* again, after the person turned it on, says no. The state alone cannot tell this.
- **The state is lent through a handle that notices the first write.** A call that wrote nothing draws
  nothing again, and nobody declares it.
- **`laid_out` ends before any event, question or drawing**: they find the state settled.
- **More is asked by traits apart**, which `KIND` names:
  - *text*, to answer an input method, a screen reader or the clipboard at once, even in the middle of a
    key: the text, its selection, what is composed, the text as laid out, the caret's box, and one
    `edit` for all that is not a key;
  - *rows*, for children built only while they show, a list, a timeline or a graph of nodes: the keys
    wanted for the part in view, each one's place, the whole's size, an entry renamed, an entry that is
    gone. The tree says which rows are held ([part 4](#4-what-keeps-an-element-itself)); the behaviour must
    give each a place, or what the person types in shows nowhere;
  - later, a tree of meaning that comes from elsewhere, for a web page
    ([ADR-0355](adr/0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md)).
- **What touches the rest of the interface is asked, and done by the tree once the call has ended**:
  take the focus, commit, set the value, copy, paste, show this place. So is what the program hears:
  a handler may then change the behaviour that spoke.
- **A drag tells how far the pointer went since the press**, beside where it is in the box: the box may
  move under it, or be shown elsewhere.
- **A behaviour asks to be woken at a time**, for a caret that blinks. It never asks for frames without
  end. No widget of the prototype's asked.
- Its contexts give it no other element, and never wgpu. An effect that it makes has the whole interface,
  under the cause of the call that made it.

**What uwui must make public with it.** A field written outside needs what uwui's own has under its hand:
the moves of a caret by cluster, word and line in a text laid out; the sums that a field of numbers works
out, which the outside field copies; a platform's habits, such as which key
moves by words; the pointer's shapes, a closed list with no *grab* today; arcs and paths for a canvas,
which has none; a style's default that is a share of a token's opacity; and the tree's `placeholder`,
which does not reach a behaviour.

**Weighed.** *Every widget on one large trait*, as Masonry and Iced: one idea, but a dock or a choice
acts on its siblings and its layer, which such a trait gives badly. Most of uwui's 29 kinds are so: the
split and its splitter, the list, tabs, menus, sections, segments, the choice, the color well.
*Composition alone*, a surface declaring its actions: the least to freeze, but no caret, no drag and
no input method outside uwui, which
[ADR-0283](adr/0283-uwuis-widgets-and-a-programs-on-one-public-path.md) asks and which a terminal
needs.

*Q1*: does a text field written outside uwui do all that uwui's does? **Yes**, in all that uwui's own tests
ask. *Q2*: which of uwui's kinds
become composed widgets, and what does moving them cost? **A check box becomes a behaviour, a choice a behaviour
with a composed list, each the same to the pixel, in meaning and in what the program is told. As many lines, in one
file rather than ten. Some 1.6 to 1.8 µs more for each that changes in a frame, 0.2 to 0.3 for each given again unchanged:
nothing in an interface where some tens change.** What moving them asked of the contract:

- a press told to the widget, and whether the pointer made it: a list opened by a key takes the focus;
- a state of ADR-0222's that the widget sets, *checked*, for sheets and meaning to read; a popup in the meaning;
- keys to a widget that is pressed too; signals made before the element that they are given to;
- a text laid out in the element's own style without copying it. A cache that keeps a text in one box alone copies it
  at each question: a measure asks for two boxes, the drawing for a third;
- the kind registered under uwui's own name, so that sheets and tokens written today still reach it;
- *changed* and *committed* told in the same way from an input and from an action, which are two contexts.

## 2. What an agent may do

Agents are not trusted; the program and its widgets are. The rules protect the person from an agent,
and an honest widget from its author's oversights. In doubt, the less an agent may do, the better.
What `main` enforces today is kept whole, its tests given as a kit that any widget's author runs. The
tree enforces each rule before a widget is called, and nothing is written before the check.

1. **Every change carries who caused it**, through signals too. An agent presses *Share…*; its handler
   sets a signal; a dialog opens at the next frame. That dialog is the agent's: it takes no focus, and
   nothing of it falls under the person's next key. *The program itself* becomes a cause, beside the
   person and an agent. **What runs takes the least trusted cause of all that was written since anything
   last ran,** whether or not it read that before: a binding that runs for the first time reads an
   agent's write too. **And a value keeps who last wrote it**: what the program does of itself on an
   agent's value, however long after, is the agent's. What the person does on it is theirs, but for a task
   that they started and that reads what an agent wrote since.
   A widget called for an agent carries it to the signals that it writes and to the time at which it asks
   to be woken. A key claimed in a layer where an agent wrote is the agent's, so that a widget's author has
   nothing to remember. An action passed on never claims more than the cause of what it answers.
2. **An action is the person's unless its declaration says that agents may run it.** The refusal says
   why. A screen reader acts for the person. A plain press stays open to agents, as today, unless it is
   guarded or runs an action of the person's.
3. **What is guarded is the person's alone**, `Element::guarded`, with all below it *and the layers that
   it opens*, as today.
4. **While a person types, an agent only scrolls that window.** The tree judges it, not the widget: a
   composition under way, or text that a widget says is not committed. Enter in a field ends it at once,
   and an agent may act. A widget that takes characters and *says nothing* of a text under way, as a
   terminal, keeps agents out for five seconds after each, a first figure to try, by the keys or by an
   input method: it cannot escape the rule by omission, nor keep agents out for ever. What types nothing,
   Tab or a button pressed by Enter, does not count.
   *What the program builds in answer to an agent still reaches the widget*: a text that takes it without
   asking who gives it loses what the person typed ([part 4](#4-what-keeps-an-element-itself)).
5. **A secret is lent to the drawing as its mask alone**, given to no agent, and never copied. *The tree
   cannot hold this for a widget that keeps its own text*: what it draws is its own. Proposed: a type of
   uwui's, `Secret`, that holds the text and lends only its mask; until then, the kit of tests looks for
   the secret in the picture, the meaning and what agents read.
6. **An agent acts on what it read.** Each answer carries a version, which the request gives back; if
   the element has changed since, the action is refused and the agent reads again. An element says
   what its value is *of*: the `x` of another entity is another value, though the number is the same.
   A value that moves by itself, a song's position, is declared not to count. The version needs no count
   kept beside each element: it is a mark made of what was read. Tried below the agents' protocol, which
   does not carry the mark yet; it carries the actions that a kind declares under its own names.

What a prompt greys for its first half second is then any element that takes a press, not uwui's
buttons alone. An agent has no focus of its own, which the attack on this draft proposed: it names the
element on which it acts, and that is enough.

**Left open: who it lets through.** What the program does in its own name is restricted by nothing: a
program that hands an agent's wish to a thread of its own, and writes the answer itself, launders it. A task
or a channel of uwui's keeps the cause. One way is open inside uwui too: *a view that the person opens on what an
agent wrote before* is the person's, whatever it then opens.

**A host's plain `Ui::build` acts as who was heard**, the least trusted of the actions that the program took and of
the signals written since the last frame; as the program itself when there was none. In `main` it acts as the person: a dialog
that it declares because an agent set a signal takes the focus, and a sync's text replaces what the person is typing.
E1c tried it: both are closed, and `main`'s tests of uwui pass. Making the program the default broke four of them.

**Left open: what it costs the honest.** In doubt the cause falls to the agent, and stays there:

- a task of the program's that once read an agent's value stays the agent's, though the person wrote that
  value since;
- what a binding copies, in a frame where an agent wrote *something else*, is the agent's;
- a list that the program refreshes with an agent's old entry in it is the agent's: in a palette open on
  it, the person's Enter no longer runs what is theirs alone.

E1c weighs how long the mark must last. A test whose name begins by `limit_` holds each of these four
(`ways.rs`).

**What the prototype taught.** A rule holds only where each way in asks it. One test for each rule was not
enough: widgets still escaped rules 1, 3 and 4 by a signal written in an action, by a wake, by a key in a
guard's half second, by an input method. A trial of each call then found ten more ways around rule 1, a
row dropped, a message sent, a queue changed in place, and two where the person's or the program's own act
passed for the agent's. Each is closed, with its test (`escapes.rs`, `guarded.rs`, `ways.rs`); others may be left. uwui's
first stage lists the ways in, call by call, and its kit of tests goes through each, *by the agent and by
the person*: a rule too wide breaks the interface as one too narrow does.

*Q3*: does each rule hold in a widget written in good faith outside uwui? **The first four, yes, in
each way tried, but for what is left open above; the fifth asks a type of uwui's; the sixth, that the
protocol carry its mark.** *Q4*: how is the cause carried through signals, and at what cost? **Beside each
write that waits, and with each value; nothing that a measure sees.**

## 3. Kinds, parts and styles declared outside uwui

- A crate declares its behaviours in a list, as tokens today, their names with the crate's prefix,
  `mixer.knob` ([ADR-0225](adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md)). The
  same kind declared twice is accepted; two kinds of one name are an error at the start.
- **Styles of its own are typed properties**, a knob's sweep, declared as
  [tokens are](adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md) and set by the same rules
  as uwui's, under the word `own`: `own sweep=200`. A theme sets them for the whole program as it sets a
  token.
- **What a behaviour draws is made of parts that it names**, a knob's body and its needle. It gives each
  its box; a sheet that styles one draws a box there in place of the kind's drawing, never adds to it.
  [ADR-0222](adr/0222-what-a-theme-is.md) has a theme place a slider's fill by a share along it: here the
  behaviour does, since only it knows where its needle points.
- A sheet that names a kind, a property or a part that no crate declares is refused at its line.
- uwui's derives work in any crate. *Not tried.*
- A text shown is a message or a literal
  ([ADR-0284](adr/0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md)), and
  each event of a pointer names its pointer
  ([ADR-0285](adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md)),
  here as elsewhere. *Not tried*: the prototype's texts are plain strings.

**Not tried either, and left to uwui's first stage:** a part that is a widget with an input of its own, or that
holds several elements, where ADR-0222 has it; states beside ADR-0222's seven; a transition of a property
of its own, which jumps today; a property set for one element from code; the refusal of a rule that sets
what a foreign kind never reads, for which the kind must say what it reads.

*Q5*: does a sheet style a foreign knob's own property and parts as it does a slider's? **Yes**, with the
limits above.

**A thing drawn by the thousand is an element first.** A timeline's clips are children, those in view
alone. *Weighed*: *items*, drawn by one behaviour and given to screen readers with a key and a box, as
Makepad and Flutter have them. They would be a second identity, a second focus and a second guard. They
can be added after 1.0 without a break, if figures ask for them. *Q6*: from how many clips in view do
elements miss the budget? **From
some 350 to 500 when all change in one frame, a zoom; from some 750 to 1,450 on a still view.** The whole
frame is counted, its renderer included, whose pace moves by two from run to run. Drawn by one element, the
same clips pass it at some 1,050 and 1,350: items would gain on a view that changes, little on a still one,
where nearly all the time goes to sending again what did not change. So elements stay first; what a frame
sends again ([part 5](#5-what-changes-and-what-a-frame-does-again)) is worth more than items.

## 4. What keeps an element itself

**A key names what is shown, not its place.** State follows it: scroll, selection, caret, undo,
composition, focus. The key is that of the *entry*: a song twice in a playlist is two entries.

- **A row where a person is busy is held**, though it scrolled away: it has the focus, a drag, or a
  layer open. Leaving a field commits it, as [ADR-0145](adr/0145-text-edited.md) says, so there is at
  most one such row for each focus, each drag and each layer.
- **It is held even if its item leaves the data**, removed by a sync or filtered out by its own new
  name, until the person is done. What it then commits says that the item is gone; an agent is refused
  in it. **When the person removes the item, the program says so**, `let_go`, and the row goes at once:
  the tree cannot tell that removal from a sync's. The list hears when a held row is dropped at last.
- **A key pressed while the held row is out of view brings it back.** On a button, Enter or Space does
  only that: nobody presses a button that they do not see. In a text, a space is typed.
- **The input method is told**: the caret's new box after a move, a box at the list's edge while the row
  is out of view, the end of a composition before its text is replaced.
- **Other rows that leave drop their state.** What must last is the program's.
- **An entry that changes its key**, a task that a server has just numbered, says so:
  `rekey(old, new)`, before the build that gives the new key. The list's state is told too, or what was
  chosen is lost. *Not told*, the old row stays held beside the new one until the person is done:
  nothing typed is lost, and the fault shows.
- **Two equal keys do not panic**, as they do today. The second is shown under its key and its rank,
  and a message says so in every build, naming the key (no test holds it); it must name the list too. The rank
  of a row that a person is busy in never changes, though its equals before it leave.
- **No element moves with its state from one parent to another.** A debt.

**A field given another text while a person types in it.** Today the program's text wins, and what was
typed is lost. *Proposed*, by the cause of [part 2](#2-what-an-agent-may-do):

- a text that answers the person's own act applies at once: a message sent by Ctrl+Enter leaves its
  field empty;
- a text that comes from elsewhere, a sync or an agent, waits until the person commits or gives up,
  and the program is told that one waits. A sync is known as such
  when nothing was heard from the person in the same frame ([part 2](#2-what-an-agent-may-do)).

What the prototype adds: *gives up* needs a gesture and an action, `revert`, which no field of uwui's has;
and a program that empties its field by giving it the same empty text again is not heard today, since
nothing changed.

*Weighed*: the program always wins, simple, but a sync eats a sentence. The owner decides, in E1c, with
what the gesture is.

**Seen, and not settled:** where the focus goes when the person removes the row that has it; whether a
plain scroll box, not only a list, should hold what a person is busy in.

*Q7*: does one rule of holding cover all of these? **Yes**, one: *busy* is asked once a frame, whatever made
the row leave; only the person's own removal needs a word more. *Q8*: what does a person's composition
become in each? **It stays with its entry**, as the text, the caret and the undo do; the input method is
told of each move.

## 5. What changes, and what a frame does again

**The tree knows what each call read.** `measure`, `draw` and `meaning` reach the world only through
their context, the part in view, the clock, a signal, which writes down what was read. What was read
changed: that call is made again, and no other. A state lent to be changed counts as changed. Nobody
declares anything. One way to forget is left, a signal read by its own `get` and not through the context:
the check below catches it in tests. *Proposed*: `get` panics within a widget's call.

- A measure made again goes up to the parent only if the size changed.
- An element that moves keeps what it drew; edges snap to the pixels after the move, not before.
- A live value ([ADR-0205](adr/0205-signals-change-uwuis-interface.md)) is read once a frame, whoever
  asks. Its meaning follows it four times a second at most, a first figure to try.
- **Meaning is computed from the tree**, never from what was drawn, and kept until something that it
  read changes. GPUI's cache of the drawing took it away, and is now turned off while a screen reader
  reads.
- A check, on in tests, makes each behaviour's drawing, measure and meaning again beside each frame, and
  compares them with what was kept.
- **What a run of an effect or a memo makes goes when it runs again**, its signals and its handlers. Else
  each run adds a handler, and one key counts twice. The branch's signals did not.
- *Proposed*: **the tree holds the graph of its signals.** On the prototype a host must enter it around
  each frame, and a behaviour that reads a signal panics where it does not.

*Not tried:* the live value and the pace of its meaning; a drawing kept as its element moves.

**What a frame leaves out** can then grow without a change of the contract: what a clip hides whole,
first, done by U1; later, the walk over unchanged branches, the part of the list that each element
gave, the area of the screen that did not change. E1 builds none of the last three. *Q9*: what would each
save, on the processor and on the GPU, a modest machine included? **On the
high tier, for one element that moves in a tree of 12,000**, a frame of some 1 to 1.3 ms: the two walks,
0.45 ms; the part of the list that did not change, sent again, 0.45 to 0.8 ms. The area alone saves the
processor nothing unless the items outside it are left out too, which needs the bounds of what is drawn to
be public; it saves the GPU nearly all its time, but a fifth of the power that waking it costs. A modest
machine was not measured.

## 6. Layers

A menu or a palette is declared as a child of the element that opens it: *this layer is open, beside
this box or at the top of the window, with this content*.

- It closes with its owner, and its state is found again through it.
- **Escape and a press outside close it**, unless its owner declares that it asks first; the owner is
  told either way. No forgotten handler traps a person. **Closed so, it stays closed though the program
  still gives it, until a build gives it no more**: a program that did not listen shows it again only by
  closing it itself first.
- **A press on what opened it is that element's**, not a press outside: else the layer closes, then
  opens again under the same press.
- It gives the focus back to what had it, else to its owner; a focus that the person moved meanwhile
  stays.
- It keeps its meaning as long as it shows, even if its owner scrolled out of view, or left its list: a
  row whose layer is open is held.
- Its guard is its owner's, and its cause that of the change that opened it: opened by an agent, it takes
  no focus. In a palette that an agent searched, Enter is the agent's
  ([part 2](#2-what-an-agent-may-do)).

*Q10*: does a palette of commands from another crate need more? **Yes, two things, both of
[part 1](#1-who-may-write-a-widget-and-how):** the keys that it claims before its field, and its active
row. With them it is a function of some hundred lines. A gamepad's intents do not reach claimed keys:
not tried.

## 7. The harder shapes

### Rows of any height, a selection beyond those built

The height of a row not built is estimated, then corrected. **The tree keeps in place the row that the person looks
at**, to the pixel, also when older rows arrive above; at the very top, nothing is kept, and new rows show. The
behaviour is told each row's height, and gives places, a scroll and a whole in `f64`: an `f32` loses the pixel
within 100,000 rows. A place far away is reached by its key, `show_row(key)`.

The selection is a set of keys, in a signal of the program's. *All* is a copy of the keys of that moment: a row that
comes later is not chosen. It is the person's alone. Each row says its place, their count and whether it is chosen.

*Q11*: **yes**. A frame of 100,000 rows costs 0.12 ms still, 0.24 scrolled. Choosing them all costs 15 ms once, and
from the first to the last 26: a frame or two late on a gesture, which a selection kept as ranges would save.

### One view shown twice

Each has its state, by its own path. What a widget makes, signals, handlers, tasks, belongs to its element:
`Children::once` makes it one time for each place where it is shown. A layer is found through its owner.

*Q12*: **yes**. An agent's path still names a layer by its root, `palette-2`, not by its owner.

### Two persons before one screen

Each event names its *seat*, which the host makes from a keyboard, a pointer or a gamepad. **A root belongs to one seat, and
its layers follow.** Each seat has its focus, pointer, modifiers, modal windows, tooltip and text under way. A modal
window stops its own seat alone. Another seat's pointer over a root reaches nothing, and does not go through it. A
menu that both use is one seat's, to which the host gives both devices. A gamepad's intent does what the key that
means the same does. A program with one seat sees nothing of this.

**An agent has no focus of its own**: it names an element, and moves the focus of the seat whose root holds it,
unless that person types. An action that names no element waits while anyone types on that screen.

*Q13*: **yes**. One palette of commands for a `Ui`; screen readers read one focus for a window, that of the seat that
acted last; what asks the person's consent is the first seat's.

### A group slanted and clipped by a shape

The group is placed after the layout, about its middle: a move lays out, styles and draws nothing again. A behaviour
gets the pointer in its own coordinates. Outside the shape, no press. A mask that only fades stops nothing, as on
the web. Screen readers, layers beside it and the input method get the straight box around.

*Q14*: **yes**, at ten angles. A thin line shows between two slanted boxes that touch. A group within a group is cut
by the straight box around the outer shape, not by the shape. A wheel scrolls a slanted list as if it were straight.
uwui's own kinds, a slider, still read the pointer on the screen: they need the move that Q2 tries.

### An element in a line of text

It stands in the text as one character, U+FFFC, whose room is the element's: the caret steps over it, erasing takes
it whole, an input method sees one character. It is measured before the text around it, within the same frame.

*Q15*: **yes**, right to left, on several lines and at three scales. Such a character typed, pasted or given by an
agent names no element. Undo brings back the key: the program keeps the entry that it names. An element does not go
through the clipboard.

## 8. When something goes wrong

- **A signal whose scope is gone.** `get` panics, naming the signal, where it was made and where it was
  read; `try_get` gives none; a late write is dropped with a message, since a task may end after its
  view. *Weighed*: the last value, which hides the fault.
- **A panic in a widget.** The host catches it, not uwui
  ([ADR-0359](adr/0359-the-contract-between-uwui-and-yuna-the-gpu-lent-the-images-and-the-failures.md)).
  The `Ui` is then only dropped. uwui drops each state, each description and each signal within a catch of its own,
  and tells the host how many panicked again, `Ui::close`. So a state never leaves the tree while a call runs:
  `unmount` too is lent it. ADR-0359 asks less, and leaks all that is left. *What no one can contain*: a state that
  holds two values that both panic as they go; and a program built to abort at a panic.
- **Fonts**: each `Ui` has its own, and nothing shared is left half changed. For one renderer to serve several
  interfaces, a font's name in what is drawn says whose fonts it is of; today the host must know it. What a set of
  system fonts for each interface costs was not measured.
- **The renderer made again**: the `Ui` holds nothing of the GPU's.
- **An interactive box that moves, comes or goes** is told to the host at each frame, by a number that changes. One
  that another box covers or uncovers is not told.
- **A `Ui` stays on the thread that made it.** Said now, since a promise of the contrary cannot be added
  after 1.0.

*Q16*: does each of these hold, the panic thrown at each call in turn? **Yes**: 491 calls, each thrown twice, the
second time with every state that panics as it goes. A neighbour with the same fonts draws the same picture, and a
renderer made again the same bytes.

## 9. What becomes of `Ui::build`

It stays public until uwui's first stage ends, so that the editor moves panel by panel, then becomes
private before the 1.0. *Weighed*: kept for ever, two ways to do one thing; removed at once, the whole
editor written again in one go.

## What the contract asks of the crates

For M6d.10a2, which decides the crates and their names. **No crate more, and none less.**

- The trait, its contexts and the signals are modules of `uwui`; a widget's crate depends on it alone in
  principle. In fact it also names `slime-input`, for keys, the wheel and the pointer's shapes, and the
  colour: the facade must give both, or each widget's author depends on two crates more.
- The kit of tests of [part 2](#2-what-an-agent-may-do) reaches what screen readers and agents read, so
  `uwui-accesskit` and `uwui-agent`. A feature of `uwui` cannot depend on them; the kit is a crate of its
  own or lives in one of theirs. Only the kit may add a crate, and not before uwui's first stage.
- Nothing is asked of the platforms.
- **The closed colour is enough** ([ADR-0392](adr/0392-uwuis-own-colour-closed-each-number-named-as-the-screens-or-lights.md)):
  no widget reads a colour's numbers, each passes on what a style gave. One thing more: a style's default
  that is a token made more transparent, which only uwui can write today.
- **Of the renderer, three things**, which each way of drawing of
  [ADR-0400](https://github.com/Slime-Corp/SlimeEngine/pull/100) must give: a group turned about its middle; a group cut
  by a shape; a glyph's name in the atlas that says whose fonts it is of.
- **What a frame sends is uwui's budget** ([ADR-0394](adr/0394-each-interface-budget-in-the-repository-of-the-code-it-judges.md)):
  the items sent are bounded by what shows, whatever the tree holds
  ([step 7](#e1b-the-four-first-cases-in-this-order)).

## What the prototype answered

**Its base** is `main` at `d95458d5`, onto which the signals of the branch `m6d1c-bench` were brought.

A *private door* is an access that uwui's public API does not give. The prototype's API gained what
part 1 lists; no widget outside reaches further. All its tests of fields, rows, canvas and palette run
with the check of [part 5](#5-what-changes-and-what-a-frame-does-again) on.

### E1b: the four first cases, in this order

All seven steps are done: **the trait holds, and so do the rules**, but for what
[part 2](#2-what-an-agent-may-do) says of the fifth and the sixth. The trait would have fallen on a private
door in step 1 or 2; the rules, on a cause that step 3 could not carry, or at more than 5 % of the frame.

The tests are in `crates/uwui-e1-widgets/tests` on the prototype's branch. The figures are in
[uwui's measurements](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#the-elements-contract-on-its-prototype-2026-12-27).

| Step | Questions | Held if | Answer, and its proof |
|---|---|---|---|
| 1. The trait compiles, with a field, a list and a knob written on it | Q1 | Each call that they make of the contexts is written. No private door | Holds, with three methods more than E1a's sketch: `unmount`, `cursor`, and `given` at each build |
| 2. A text field in another crate | Q1 | It passes the tests that `main` has of its own field | Holds. `main`'s tests of its field, of a host's questions and of the clipboard pass on it (`field.rs`, `questions.rs`, `clipboard.rs`; the one that `main` ignores is ignored). So do 39 of the 40 of `guard_tests.rs` (`guard.rs`): the last reads a notification's button, which no public call finds. Of `guarded_control_tests.rs`, those that a field or a knob can meet (`guarded.rs`). *Not carried over*: `guarded_layer_tests.rs`, on uwui's own layers, choice and color well. Beside uwui's own, the same input gives the same picture and meaning (`twin.rs`), the pointer's shape, *gives up* and an area that grows apart |
| 3. The cause carried through signals | Q3, Q4 | A dialog opened by an agent's press, through a signal, a task and a timer, puts nothing under the person's next key; one test for each rule; 1,000 labels changed by signals, at most 5 % more a frame | Holds (`causes.rs`, `escapes.rs`, `ways.rs`), where a host's plain build makes the dialog too since E1c. No cost shows |
| 4. Rows that a person edits, reordered while others load | Q7, Q8 | While the person types, then composes, a row is moved by one, sent across the list's edge, removed by a sync and by the person, doubled, filtered out by its new name, numbered by a server: text, caret, undo and composition stay with the entry. A text given by the person's own act applies; by a sync, it waits | Holds in each (`rows.rs`) |
| 5. A canvas from another crate: a timeline whose clips are elements, and a knob | Q3, Q5, Q6 | A screen reader's tree and an agent's request reach a clip's action; a sheet sets the knob's own property and replaces its part; the frame with 100 to 5,000 clips in view | Holds (`canvas.rs`); its frame, [part 3](#3-kinds-parts-and-styles-declared-outside-uwui) |
| 6. A palette of commands from another crate | Q10 | One test for each rule of part 6; the arrows move the list while the field has the focus | Holds, composed of public parts alone (`palette.rs`) |
| 7. One indicator that moves on the editor's tree | Q9 | One element drawn a frame; what is sent bounded by what shows; the time that each part takes; the GPU's time and power | Holds: one element drawn of 12,488, and 3,234 items sent to the GPU, what shows and no more, a glyph each |

**Not checked:**

- uwui's lowest machine, the owner's modest laptop: its command waits in
  [the checks by hand](PLAN.md#checks-by-hand-waiting-for-the-owner).
- The calls made again though nothing that they read had changed: the check compares, it does not count
  them. One element is drawn where one changed, which step 7 counts.
- A person who uses these widgets: all was driven by tests, no window was opened.
- The auto-scroll of a drag held at an edge.

### E1c: the five others, then Yuna, then the decisions

The seven cases hold. The trait changed in one place, `unmount`, and gained what the parts above say. Each test is in
`crates/uwui-e1-widgets/tests`, two in `crates/uwui-render/tests`. The figures are in
[uwui's measurements](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#the-elements-contract-on-its-prototype-2026-12-27).

| Case | Questions | Held if | Its proof |
|---|---|---|---|
| Rows of any height, a selection beyond those built | Q11 | What the person looks at does not move by a pixel while heights above are corrected; 100,000 rows selected without building them | `feed.rs`; its frame timed |
| One view shown twice | Q12 | Each state apart; a layer opened by one belongs to it | `twice.rs` |
| Two roots, two gamepads | Q13 | Neither focus moves by the other's input; what an agent's move of the focus means is said | `seats.rs` |
| A group slanted and clipped that moves | Q14 | A press lands where it shows, at ten angles; the box given contains the shape | `group.rs`, here and in `uwui-render` |
| An element in a line while an input method composes | Q15 | The composition's place is right on both sides; erasing takes the element whole | `mentions.rs` |
| Yuna | Q16 | A panic thrown at each call of a widget in turn, its state's drop included, the `Ui` dropped, another drawing the same picture with the same fonts; the renderer made again, the same bytes; every move of an interactive box told | `failures.rs`, `remade.rs` |
| What moving uwui's kinds costs | Q2 | A check box and a choice moved, their lines counted; a frame where 1,000 of them change, before and after | `moved.rs`; its frame timed |

**Lines of code**, uwui's own then outside: the check box some 110 and 138, the choice some 320 and 314. **Not
checked:** a window, a real gamepad, a real input method, a screen reader; all was driven by tests.

**Decided without a case of their own,** the owner choosing in E1c:

- a field given another text while a person types, and the gesture that gives up
  ([part 4](#4-what-keeps-an-element-itself));
- a secret held by a type of uwui's ([part 2](#2-what-an-agent-may-do));
- a signal read once its scope is gone ([part 8](#8-when-something-goes-wrong)), which the branch's
  signals already do;
- how long `Ui::build` stays public ([part 9](#9-what-becomes-of-uibuild)).
