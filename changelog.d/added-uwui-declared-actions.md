- **Breaking.** A program declares its actions once (`uwui::declaration`): a name, a label, a
  description, a family, typed parameters, whether agents may run it and whether it can be undone.
  `Ui::set_actions` gives them to its interface, whose shortcuts, palette, menus and buttons run
  them (`Element::runs`, `Ui::menu_item_for`), and the program reads `ActionKind::Run`, in place of
  `ActionKind::Command`. An action is the person's alone until it is declared for agents: no agent
  runs it, by its name, by what shows it, nor by the person's next key. `Ui::set_unavailable` greys
  what runs an action that cannot run now. `Ui::set_gestures` names what the buttons of the mouse
  do. A table of shortcuts that names neither an action nor a gesture is refused.
  `PaletteCommand` goes: `Ui::open_palette` lists the declared actions, `Ui::open_palette_of` a list
  of its caller's, `Ui::open_shortcut_sheet` takes its title alone, and a notification's buttons run
  actions (ADR-0382).
- The focus keeps who gave it (`Ui::focus_given_by`): what an agent focused, or opened as a menu or a
  dialog, never has the person's next key run what asks the person.
- **Breaking.** `ElementState::unavailable` says that an element's action cannot run now, apart from
  `ElementState::disabled`, the program's own; `ElementState::shows_disabled` says either.
- The editor's operations are declared so (`slime_editor::actions`, in place of
  `slime_editor::OPERATIONS`): *Undo* and *Redo* are greyed
  while nothing is to undo or to do again, and *Repeat the last operation* repeats the last step of
  who asks it, never an agent's for the person.
