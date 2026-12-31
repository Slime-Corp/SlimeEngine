# 0401. uwui's widgets composed, or one public trait; its own kinds on it; `Ui::build` closed at its first stage

- Status: Accepted; supersedes in part [0140](0140-the-tree-of-elements.md) (how a program builds, and what runs a
  builder again), [0148](0148-widgets.md) (each widget a kind of the tree) and [0222](0222-what-a-theme-is.md) (who
  places a part along a share)
- Date: 2026-12-27

## Context

[ADR-0283](0283-uwuis-widgets-and-a-programs-on-one-public-path.md) promised that what a widget of uwui's can do, a
program's can. [ADR-0294](0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md) had E1
design how, on a prototype thrown away. There, a button, a field, a list, a timeline, a knob, a palette of commands, a
check box and a choice were written outside uwui. The field passes the tests of uwui's own; the check box and the
choice draw, mean and tell the same as uwui's.

Four ADRs hold the rest of the contract:
[0402](0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md), what keeps an element itself;
[0403](0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md), who acts;
[0404](0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md), frames, layers and
shapes; [0405](0405-what-fails-in-uwui-a-signal-gone-a-widget-that-panics-a-ui-dropped-whole.md), failures. **Until
uwui builds them, `main` works as before.** uwui's first stage builds the trait, keys, causes, layers and failures,
and moves uwui's kinds. What [uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages)
gives to a later stage stays there, a person's seat, a group cut by a shape, an element in a text, a view shown twice,
a secret wiped from memory: the first stage's types leave them room, and M6d.10b may bring one sooner.

## Decision

The owner's decisions of 2026-12-27: the contract adopted, uwui's own kinds moved onto it in its first stage,
`Ui::build` closed there. The rest follows from the prototype.

**Most widgets are composed.** A function puts elements together; what its parts share is a signal of its own. An
element may declare its role, name, value and actions, that it takes the focus or a press, the keys that it claims
before the child that has the focus, the row that is active in it, and a layer that it opens. `Children::once` makes
such a signal, a handler or a task one time for each place where the widget is shown, and drops it with the element.

**A widget that measures, draws or takes input is a *behaviour*,** one public trait, `Behaviour`, for uwui's and for a
program's. The program gives its *description* at each build; the tree keeps its *state*.

| Call | When |
|---|---|
| `mount` | The first state, from the first description |
| `given` | At each build, the description changed or not: a program that gives *off* again says no |
| `measure`, `laid_out` | The size of its content; its box known, before any event or drawing |
| `draw`, `cursor`, `meaning` | What it draws, the pointer's shape, what screen readers and agents read; they change nothing |
| `input`, `act` | A person's input; an action asked by a key, a screen reader or an agent |
| `unmount` | It leaves the tree |

- `mount`, `draw` and `meaning` alone have no default. [The trait as
  tried](https://github.com/Slime-Corp/SlimeEngine/blob/60ae46a043a010fdec858f2ae243d12b1d21404f/crates/uwui/src/behaviour.rs)
  holds each signature.
- *Text* and *rows* are traits apart, which its `KindSpec` names.
- The state is lent through a handle that notices the first write; nobody declares a change.
- Each call reaches the world through its context alone: no other element, and nothing of the GPU's. What touches the
  rest is asked, and done once the call has ended.

**All of uwui's own kinds move onto it in uwui's first stage.** `Kind` closes on a box, a text, an image and a
behaviour. A *surface*, which shows an image that the program draws, and a viewport are behaviours. What the ADRs of
each kind say that it does stands.

**Kinds, properties and parts are declared by any crate,** as tokens are
([ADR-0238](0238-tokens-typed-named-in-code-declared-by-each-crate.md)):

- A kind's name carries its crate's prefix, `mixer.knob`; uwui's own keep theirs, so that today's sheets still reach
  them. Two different kinds of one name are an error at the start.
- Its own typed properties are set by a sheet under the word `own`: `own sweep=200`.
- It names its parts and gives each its box, a moving part's too: only the widget knows where its needle points. A
  sheet that styles a part draws a box there in place of the widget's drawing.
- A sheet that names what no crate declares is refused at its line.

**What makes a part of the interface again.** [ADR-0205](0205-signals-change-uwuis-interface.md) stands: a view's
function runs once, and a closure given where a value would be, a text or a class, changes that value alone. For a
part whose *elements* depend on a signal, a program adds `Children::live(key, element, builder)`: the builder runs
again each time a signal that it read changes.

- The first builder given is kept as long as the child stays: what changes comes to it by signals, never by the values
  that a later builder captured.
- A child is matched by its key: of the same kind, it keeps its state; of another, it is removed and made anew; not
  given again, it is removed.
- A list's builder runs again too when other rows show.
- A root's builder is the program's view, given once
  ([ADR-0226](0226-an-application-started-in-one-call-each-root-given-its-look.md)).

**`Ui::build` closes to programs in uwui's first stage,** before Pluto begins. The engine's editor keeps its uwui
until its port ([ADR-0399](0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md)),
then moves panel by panel, each old panel a `live` child that reads one signal, a count of its changes.

**What the types must hold before the 1.0,** a break after:

- `Committed` says why: Enter, the focus that left, a layer that closed, an entry gone. A chat sends on the first
  alone;
- a press gives the pointer, its device and its button
  ([ADR-0285](0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md));
- `Chosen` gives the option's key, not its place: a sync may reorder the options;
- a widget's texts for a person are a message or a literal
  ([ADR-0284](0284-uwuis-text-a-message-or-a-literal-from-its-authoring-api-fluent-later.md));
- a structure that uwui may add to, `RootSettings` first, is built by a constructor.

## Alternatives considered

- **Every widget on one large trait,** as Masonry and Iced: one idea, but a dock or a choice acts on its siblings and
  its layer, which such a trait gives badly.
- **Composition alone:** almost nothing to freeze, but no field, terminal or timeline outside uwui.
- **The trait for programs, uwui's kinds as they are:** less work, no cost, but two ways to keep, and what a program
  lacks would not show in uwui.
- **`Ui::build` open until the editor's port, or for ever:** two ways to do one thing during all of Pluto.
- **Items drawn by the thousand by one widget,** each with a key and a box: a second identity, focus and guard.
  Elements hold the budget to some 350 to 500 clips that all change in a frame, some 750 to 1,450 still. Items can
  come after the 1.0.

## Consequences

- One more widget that changes in a frame costs 1.6 to 1.8 µs more than uwui's own today, 0.2 to 0.3 µs given again
  unchanged
  ([measured](https://github.com/Slime-Corp/uwui/blob/6b912a0f122f370edf2d955a98c3df08d888d647/docs/measurements.md#two-of-uwuis-kinds-written-outside-it)):
  0.1 ms for fifty.
- As many lines, in one file rather than ten: some 110 and 138 for the check box, 320 and 314 for the choice.
- uwui makes public what its own field has under its hand: a caret's moves in a text laid out, the sums of a field of
  numbers, a platform's habits, the pointer's shapes, arcs and paths, a style's default made of a token's opacity.
- A widget's crate depends on `uwui` alone if uwui gives again `slime-input`'s keys and its colour. No crate is added,
  but perhaps one for the tests of ADR-0403.
- `uwui`'s contexts carry no type of a GPU library:
  [ADR-0400](0400-the-gpu-reached-directly-uwui-then-the-engine-leave-wgpu.md) changes nothing here.

## Validation and reconsideration

Tried, on the prototype: the trait, *text*, *rows*, the kinds, properties and parts, `live`, `once`, two kinds moved,
compared by what they send to be drawn. One difference is known: the help shown as a key opens the list.

Not tried:

- a closure given for a value, on this contract, and a root's view given once;
- an element that is no behaviour declaring its role, name, value, actions, focus or press; a surface and a viewport
  as behaviours;
- a derive in another crate; a transition of a crate's own property, one set for one element from code, a rule that
  sets what a kind never reads;
- a part that is a widget or that holds elements, and a theme's own parts, which [ADR-0222](0222-what-a-theme-is.md)
  has; states beside its seven;
- the five types above; a gamepad's intents for claimed keys;
- a modest machine, a person, a real screen reader.

Another decision is justified if moving the kinds makes a frame of the editor pass its budget.
