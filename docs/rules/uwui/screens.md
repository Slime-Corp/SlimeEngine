# Screens in Rust; in files for games

Concerns: `crates/uwui`, `crates/uwui-macros`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

Where the structure of a screen is written: in Rust for every program, and, once it is built, in files too for the interfaces of
games, whose menus are tuned by looking at them. It concerns uwui's core, the crate `uwui`, and `uwui-macros`.

- **Programs write their screens in Rust,** the engine's editor among them. Their colours, sizes, styles, shortcuts and docks stay
  in [files](documents.md), which a running program will [take again at once](reload.md). uwui reads no screen from a file yet, not even a game's.
  ([ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))

## Not built yet

### At uwui's Stage 1

- **The way is kept open for files:** a kind of element is registered by its name, and an element can be reached by its own name.
  ([ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))

### At uwui's Stage 2, for games

They come with a game's HUD and pause menu, which end [that stage](stages.md). A *layout* here is a screen's structure, not
[a dock's layout](dock.md).

```kdl
layout game-page {
    column class=page {
        button back text=Library action=page.close
        image key-art class=key-art
        label title class=title
    }
}
```

- **A game's interface may be written in files.** They are read within limits and fuzzed, as all content from outside, and reloaded
  with the state kept.
  ([ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))
- **A file holds named layouts, each a tree of elements.** A node's name is the element's kind; its first argument, the element's
  name, which is optional and unique in its layout; its properties, the classes, the literal texts and the action.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))
- **It holds no expression, no condition and no loop.** The items of a list or a grid come from code. What shows or not is a *slot*, a
  named place that code fills with a view, or a named element whose display code sets.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))
- **It holds no style.** An element takes classes, which [style sheets](styles.md) style; its own style is written in code.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))
- **An element may name an [action](../../adr/README.md#topics-without-a-page) that the program declares,** `action=page.close`: a press does what a shortcut that
  names it does, so that a new button for an existing action needs no change of code. Code may not give that element a press of its
  own: the macro refuses it, and a reload notes it.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md),
  [ADR-0293](../../adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md))
- **A kind that another crate gives** is named with that crate's prefix, `m3e.fab`. The crate registers the kind with uwui, as it
  registers what builds it. ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))
- **Code reaches a named element by its name,** with the methods of an element made in code. What it gives it, a value, a handler, a
  slot's view, is a *binding*. The macro [`files!`](documents.md#not-built-yet) makes a type for each layout and a method for
  each name: the compiler refuses a name or a kind that code binds and the file lacks, a name that is a keyword of Rust, and two
  names that become one in Rust.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md),
  [ADR-0226](../../adr/0226-an-application-started-in-one-call-each-root-given-its-look.md))
- **These methods are generic, compiled in the program's crate,** and reach uwui's runtime only through functions that are neither
  generic nor inlined: [a reload of the code](reload.md) needs it.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))
- **A layout from outside, as a mod's, is bound by its names while the program runs,** and they are checked as it is read.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))
- **A name keys its element among its siblings;** an element without one is keyed by its place among those without. So a named
  element keeps its state, its scroll or its focus, when another is added before it. Two cases start it again: it moves under
  another parent, or an element is added before an ancestor that has no name.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))
- **A file that changes is applied between two frames.** The view's function does not run again. Its bindings are applied again by
  name, and their closures run once each. Elements of the same key keep their state, and the view its signals; what slots and lists
  hold is made again, and its state starts again.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))
- **A file that does not read leaves the last good layouts in place,** and gives its error, its file and its line.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))
- **A binding whose name is gone, or whose element is now of another kind, waits,** with a note, and applies again once the element is
  back. A new name that code must bind needs a change of Rust.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md))

### Later

- **A [component's parts](parts.md) in files,** when the engine's mods ask for it, before the engine's Stage 8, take the same notation, in
  a file of their own: every node is a part, the node's name is the part's, and `slot=` names the application's content that the
  part shows, as `parts switch { track { thumb { icon slot=icon } } }`.
  ([ADR-0225](../../adr/0225-layouts-written-in-kdl-reached-from-code-by-their-names.md),
  [ADR-0357](../../adr/0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md))

## See also

- [The tree of elements](tree.md): what a key keeps
- [Code and files reloaded in development](reload.md): how a change of Rust, or of a file, reaches a running program
- [The engine, a host of uwui](../engine/engine-host.md): what decides whether games' interfaces stay on uwui
