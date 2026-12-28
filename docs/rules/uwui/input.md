# Input and focus

Concerns: `crates/uwui`, `crates/uwui-types/src/input.rs`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Which events an interface takes from the program around it, as a game; where the *focus* goes, the element that the keys reach first; how
a *shortcut* names an action. The crates are `uwui` and `uwui-types`.

An interface stacks one tree of elements or several over a window, each with its *root*. A *modal* root, as a dialog's,
[keeps the input](layers.md) while it is open.

## What the interface takes

- **One vocabulary of input,** `uwui::input`, held by `uwui-types`, without a windowing library: the crates that open windows translate the system's
  events into it. ([ADR-0142](../../adr/0142-input-and-focus.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **Input becomes actions:** a press, a value set, or an *intent*, next, previous, a direction, accept, cancel. An agent, a screen
  reader and the program send the same ones, within the same limits: a button disabled, hidden or under a modal root is not pressed.
  [An agent may do less](../../adr/README.md#topics-without-a-page).
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md), [ADR-0142](../../adr/0142-input-and-focus.md))
- **The interface does what changes it alone,** a scroll, a tab chosen, the focus moved. The rest waits in a queue, which the program
  takes (`Ui::take_actions`) and turns into commands of its own.
  ([ADR-0132](../../adr/0132-the-engines-ui-framework.md), [ADR-0142](../../adr/0142-input-and-focus.md))
- **It hears each event before the program,** and keeps from it:
  - a press of any button of the mouse on what it draws, even a mere box or text, and its release;
  - the wheel there, and over a list or a box that scrolls;
  - a key that the field in focus takes, or a shortcut names; Tab, an arrow, Enter, Space or Escape while an element has the focus;
  - what an input method composes, while a field has the focus;
  - every press, key and wheel, while a modal root is open.

  ([ADR-0145](../../adr/0145-text-edited.md))
- **The rest reaches the program too,** as the pointer's moves and the keys let go, unless they move the window by
  [uwui's bar](frame-bar.md) or open [the bar of menus](layers.md). A key pressed and not taken still gives its intent to the queue:
  Escape with nothing in focus cancels, and reaches the game.
  ([ADR-0145](../../adr/0145-text-edited.md), [ADR-0150](../../adr/0150-layers.md),
  [ADR-0326](../../adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md))
- **To let presses through to a game's world, draw nothing there:** no fill, border, shadow, text or image.
  ([ADR-0145](../../adr/0145-text-edited.md))
- **A root over another takes the pointer only where it acts:** where it draws, takes a press, scrolls or takes drops. Elsewhere the
  roots below get it, as a pause menu below a game's display. A layer takes it wherever its box lies, a modal root everywhere.
  ([ADR-0268](../../adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md))

## The focus

- **Buttons, fields and [widgets](../../adr/README.md#topics-without-a-page) hold it,** while shown and not disabled. A press on one gives it. A press on none takes it
  away, unless a modal root is open: a field commits its text, and the keys are the game's again.
  ([ADR-0142](../../adr/0142-input-and-focus.md), [ADR-0145](../../adr/0145-text-edited.md))
- **Tab follows the tree's order, around; an arrow goes to the nearest element on screen that way.** Both stay in the top modal root, or
  in the root that has the focus. With no focus, an arrow gives none.
  ([ADR-0142](../../adr/0142-input-and-focus.md), [ADR-0145](../../adr/0145-text-edited.md))
- **A focus that the pointer gave leaves the keys to the program,** so that a click on a button does not cost a player the arrows; but a
  field takes them, and so does an open menu or list. A focus that Tab gave takes them until a press elsewhere.
  ([ADR-0152](../../adr/0152-the-dev-overlay-on-the-engines-interface.md))
- **When no focus takes the keys, Tab enters the interface:** at the first element, or after the one that a press gave the focus. A game
  [turns this off](../engine/engine-host.md) (`Ui::set_tab_enters`); a modal root takes Tab all the same.
  ([ADR-0153](../../adr/0153-tab-and-f6-in-a-games-interface.md))
- **F6 goes to the first element of the next *pane*,** an element so marked (`Element::pane`), then of the next root, one without panes
  being one place, then to nothing; Shift+F6 goes back. It first closes the layers that close as the person leaves them, and does
  nothing under a modal root. A game's interface is entered so, and takes this key while it holds something to focus.
  ([ADR-0153](../../adr/0153-tab-and-f6-in-a-games-interface.md), [ADR-0172](../../adr/0172-regions-of-tabs.md))
- **The focus shows to the keyboard.** Given by a key, an agent or the program, it is `FocusVisible`, for a ring, and `Focused`, for a
  field's border; given by the pointer, `Focused` alone. ([ADR-0149](../../adr/0149-the-looks-foundations.md))
- **Each window keeps its own focus,** also while another has the system's; a drag under way is then given up.
  ([ADR-0256](../../adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md),
  [ADR-0264](../../adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md))

## Shortcuts

- **They are documents** [in KDL](documents.md). In a *scope*, `global` or the class of an element around the focus, the innermost first, a
  *chord*, modifiers and a key, names [an action that the program declares](../../adr/README.md#topics-without-a-page). A later table wins over an earlier one, for
  one chord of one scope. ([ADR-0142](../../adr/0142-input-and-focus.md),
  [ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md),
  [ADR-0293](../../adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md))
- **A chord names what a key means,** the key labelled Z on any layout; the keys that move a player go by their place.
  ([ADR-0142](../../adr/0142-input-and-focus.md))
- **`Primary` is Ctrl on Linux and Windows, ⌘ on macOS;** `Ctrl` is the Control key everywhere. A field's own keys, as copy, follow
  `Primary` too. A menu shows a chord as its platform writes it, `Ctrl+Shift+Z` or `⇧⌘Z`.
  ([ADR-0241](../../adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md))
- **A field takes its keys before the shortcuts:** a letter runs none, and Ctrl+Z undoes the typing. Tab, Escape, and the up and down
  arrows in a field of one line, pass it by and act on the focus. ([ADR-0145](../../adr/0145-text-edited.md))
- **A key held gives a shortcut's action once,** lest a panel flicker. Fields, lists and sliders follow its repeats.
  ([ADR-0154](../../adr/0154-floating-panels-and-held-keys.md))
- **A chord may end with a button of the mouse,** `Alt+LeftButton`, which the program itself reads (`Ui::button_command`). It holds
  whatever modifiers are held beside its own, and the chord that names the most wins; a key's chord names every modifier held.
  ([ADR-0160](../../adr/0160-two-viewports-and-blenders-way.md))

## Pointers

- **Each event of a pointer names it and its device:** the mouse, pointer 0, or a finger. The tree follows one, the first finger down or
  else the mouse; a second finger does nothing.
  ([ADR-0285](../../adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md))
- **A pen acts as the mouse.** Its pressure and tilt are withdrawn until one of the owner's projects asks for them.
  ([ADR-0318](../../adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md),
  [ADR-0353](../../adr/0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md))

## Not built yet

- **Touch,** at uwui's Stage 1, before its components: hover, press and capture (what holds the pointer) kept for each pointer; the
  gestures of the fingers and the touchpad, recognised by uwui; scrolling with inertia. A press then tells its pointer, device and
  button. ([ADR-0285](../../adr/0285-every-pointer-named-in-the-hosts-events-the-tree-following-each-with-touch.md),
  [ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md))
- **Gamepads,** at Stage 2: the same intents, on the one focus that serves the keyboard and screen readers.
  ([ADR-0181](../../adr/0181-uwuis-scope.md),
  [ADR-0354](../../adr/0354-uwuis-stages-to-its-1-0-each-ended-by-a-program-the-core-alone-frozen.md))
- **Several persons before one screen,** after Stage 1, whose types leave room for it. The host makes each a *seat* of their devices: a
  focus, a pointer, modal windows, a text under way. A root and its layers belong to one seat; another's input does nothing there. An
  agent moves the focus of the seat that holds the element it names, unless that person types. A program with one seat sees nothing of
  this.
  ([ADR-0401](../../adr/0401-uwuis-widgets-composed-or-one-public-trait-its-own-kinds-on-it-ui-build-closed-at-its-first-stage.md),
  [ADR-0404](../../adr/0404-what-a-frame-of-uwui-does-again-its-layers-seats-groups-and-elements-in-a-text.md))

## See also

- [Layers](layers.md): the focus as a menu or a dialog opens and closes
- [Fields and secrets](fields.md), [input methods](input-methods.md)
- [Roots and targets](targets.md), [the host's API](host-api.md): how events come, and to which window
