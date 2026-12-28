<p align="center">
  <img src="logo/uwui.svg" alt="uwui's logo: a blue drop with eyes and a smile, above the name uwui" width="192">
</p>

# uwui

uwui is SlimeEngine's UI framework, for the editor and for the interface of games
(`docs/adr/0132-the-engines-ui-framework.md`, `docs/adr/0179-the-framework-named-uwui.md`). It runs
without a GPU or a window: what it draws leaves it as data. Today it holds its text
(`docs/adr/0136-the-interfaces-text.md`), its display list
(`docs/adr/0139-text-drawn-and-the-display-list.md`), the tree of elements, their typed styles and
their layout (`docs/adr/0140-the-tree-of-elements.md`), and the style sheets and themes that style
them (`docs/adr/0141-style-sheets-and-themes.md`), the input and the focus
(`docs/adr/0142-input-and-focus.md`), what the tree means to agents
(`docs/adr/0143-what-agents-see-of-the-interface.md`), fields of text and of numbers
(`docs/adr/0145-text-edited.md`), what changed in the tree's meaning, which screen readers read
(`docs/adr/0146-screen-readers.md`), the widgets of a panel and the editor's look
(`docs/adr/0148-widgets.md`), and themes that compute their colors, transitions and the look's other
foundations (`docs/adr/0149-the-looks-foundations.md`).

Its logo is not under the code's licenses: its author keeps its rights, and
[`logo/README.md`](logo/README.md) says how it may be shown
([ADR-0183](../../docs/adr/0183-uwuis-logo.md)).

## Role

- `tree::Ui` is an interface: its roots, each named by a key, on a target, in a direction
  (`Ui::add_root`), each filling its target at the size and scale that the target's host gives
  (`Ui::set_target_size`), and their trees of elements, kept from one frame to the next in an
  arena. A host removes a target as its window closes (`Ui::remove_target`): its roots go, and its
  number is refused from then on
  (`docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`). `Ui::build` runs a builder
  when the revision that it reads moved, and matches the elements it adds with those before by their
  keys, so that their state and scroll survive; `Ui::frame` styles again the elements that changed,
  lays out by flexbox and grid the roots where something changed, mirrored for a root laid out from
  right to left, draws again what changed or moved, and gives the main target's display list, with what it did
  (`FrameStats`): among it, the elements that its walks visited, which a frame costs even when
  nothing changed (`docs/adr/0186-counters-and-ratios-in-ci.md`). Its elements
  (`tree::Element`) are boxes, labels, parts of images, buttons, boxes that scroll, lists that build
  and lay out only the rows that show, and fields of text and of numbers, each with its classes.
- `theme::StyleSheet` holds rules that select elements by kind, classes, key, states and ancestor
  and set a part of their style, a document of KDL, read by the code that `uwui-macros`'s derives
  generate, each number of its field's measure, a length, a duration or a number, and a text named
  by a theme too; `theme::Theme` holds the named values that the rules give, a document of KDL whose
  groups give each value its kind, a color, a length, a duration, a number or a text, which may
  name each other and compute colors in OKLCH (`mix`, `lighten`, `darken`, `alpha`)
  (`docs/adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md`). `Ui::set_style`
  styles an interface with them, its themes stacked, the last that gives a name giving its value,
  their errors each at its line, gathered (`DocumentErrors`)
  (`docs/adr/0149-the-looks-foundations.md`). A rule becomes a list of typed
  declarations, which the cascade applies to a `Style` without reflection; a rule for a kind sets
  only what that kind reads of a style
  (`docs/adr/0229-styles-typed-as-declarations.md`). An element's style starts from its kind's
  defaults, under every rule, which hold no color of their own: they take the core's seven
  *roles*, `canvas_text`, `accent` and the others, which each look gives and which fall back to
  the colors that an interface given no theme draws in
  (`docs/adr/0230-the-cores-roles-and-each-kinds-defaults.md`). An element's code writes its own
  style, `Element::style(|s| s.padding(12.0).hover(|s| ...))`, the declarations that it sets for
  its base and its states, with the place of the call (`style::OwnStyle`, `style::StyleBuilder`);
  the cascade takes it in the *mask order*: the rules in their order, then the own base where the
  last rule that set a field names no state, then the own states that hold. A hover or a press set
  in code offers no field that lays out
  (`docs/adr/0231-an-elements-own-style-written-in-code.md`).
- `theme::Token` names a theme's value in code, of one of four kinds, `Color`, `Length`,
  `Duration` and `Number`, with a fallback: `s.padding(SPACE).background(FACE)`. A crate lists its
  tokens (`theme::Tokens`) and a program declares each list once, `Ui::declare_tokens`;
  `Ui::set_style` reads each declared token in its kind, refuses a value of another kind, and gives
  a token that the themes lack its fallback, with one warning. The core's roles are tokens,
  `theme::ACCENT` and the others. Density and high contrast reach a token through the themes that
  give its name, never a number written in code
  (`docs/adr/0238-tokens-typed-named-in-code-declared-by-each-crate.md`).
- `preferences::Preferences` is what the user chose over every look, which a host gives with
  `Ui::set_preferences` from the system's, and a program from its user's choice, which comes
  first (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`): the size of text, a curve (`preferences::TextSize`), scales every text's
  size but icons', whoever wrote it, and a list's rows, whole in pixels of the screen; less motion
  ends transitions at once. Density and more contrast are not preferences: they choose the look's
  themes, which reach what code writes by the themes' names only, so that a length or a color that
  code writes as a number stays the author's
  (`docs/adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md`).
- A style's `transition` moves a change of it over time: every color that the style holds, as
  `uwui-macros`'s derive lists them, and its opacity, elements that move alike sharing the style
  that they show (`docs/adr/0232-transitions-read-the-derives-colours-and-share-what-they-show.md`);
  and a section's height as it opens or folds, which less motion drops (`Ui::set_preferences`); a
  frame says whether one goes on (`FrameStats::animating`), and a program that draws only when
  something changes reads, for each target, whether it moves (`Ui::animating`) or needs the next
  frame for a change or the rows of a list (`Ui::needs_frame`), and when its next frame is due on
  its own, a tooltip's rest or a notification's end (`Ui::next_frame_due`). A style's paint holds an opacity, which its descendants share; the
  display list places boxes, images and clips on whole pixels of the screen; a text's style names
  OpenType features (`TextStyle::features`); an element focused by the keyboard, an agent or the
  program is in the state `FocusVisible`, one that the pointer focused is not.
- The host gives `Ui` its times (`time`, held by `uwui-types`, `docs/adr/0227-the-time-that-motion-reads.md`), in whole
  nanoseconds: `Instant`, a time of the host's clock, which counts a suspend, and `RootTime`, a
  time of a root's clock, which cannot be mixed. Before each frame of each target, when it shows
  and where that time comes from (`Ui::set_frame_shown`), which that target's motions read: the
  frame's start, as the engine gives it, predicted from the platform's presentations, as uwui's
  desktop host does on Wayland, or on the grid of the platform's signals where it reads none
  (`FrameSource`); before what comes without an event, the program's step at a rest's end, the time
  alone (`Ui::set_now`); with each input event, when it came (`host::Event`), its
  reception or the platform's own time anchored on the host's clock (`EventSource`); each root's clock, its time and its speed, by
  default the host's at speed 1, read at its target's frame's time (`Ui::set_root_clock`). What follows which clock is `RootClock`'s: in short, what
  answers a person follows the host's, the rest its root's, which a paused game holds, and a layer
  follows the root that it opens over. The host gives the waker by which any thread asks it for a
  step (`Ui::set_waker`, `Ui::waker`), which draws a frame only if the interface then asks one.
- The host gives `Ui` a person's input as events (`host`, `Ui::event`,
  `docs/adr/0249-the-hosts-api-its-items-and-their-table.md`,
  `docs/adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md`): the
  pointer, the wheel, the modifiers, the keys and input methods, in the types of `input`, held by `uwui-types`,
  each event with its *target*, where it came, and its time, each answered at once, taken or not,
  which a game then leaves; the moves of a frame gathered by the host, as one; the platform's
  copy, cut and paste, the answer to a read of the clipboard, an input method's edit around
  the caret, and the window's focus given or taken, which ends a drag and Alt alone
  (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
  The host tells the program that the system resumed, with the time suspended (`Ui::resumed`), an
  action without an element in its queue, which only a host sends
  (`docs/adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md`).
  After each frame and each event that it took, the host reads what each target
  shows and asks (`Ui::outputs`), only what changed: the pointer's shape; the input method on as a
  field's input starts, a secret or not, of one line or several, off once no field holds the focus;
  the box of the caret, or of the clause that the method converts; who changed the text around the
  caret, the method or another
  (`docs/adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md`);
  the text to write on the clipboard and the reads of it asked, numbered, each answered by an event;
  what the window's frame asks of the platform. The outputs are the host's: a second reader would take its changes. The host asks what an input method asks,
  answered from the live state, in the unit that it counts in (`host::TextUnit`): the text around
  the caret (`Ui::text_around`), a range's box (`Ui::range_box`), the character at a point
  (`Ui::character_at`)
  (`docs/adr/0255-the-clipboard-through-the-outputs-and-the-hosts-questions.md`), and what a point
  is for the platform, the interface's, a part of the window's frame or neither (`Ui::point_kind`),
  which Windows' hit test reads. Where the platform draws no bar, the host gives a window's target
  a frame (`Ui::set_window_frame`): uwui draws its bar, the window's title and the buttons that the
  platform allows; a root of its own, the lowest of its target, which no modal root stops, never the
  window's root, out of F6's and Tab's way; a drag on its caption, a double click, a secondary
  click, an edge and each button ask the platform through the outputs, the press given up to it
  (`docs/adr/0326-uwuis-bar-in-a-frame-of-its-own-the-kinds-of-a-point-m6d7e2-cut-in-three.md`).
  Where the platform keeps a frame of its own around the bar, Windows', it has no margins and
  resizes by its top edge alone, and only its buttons ask anything (`WindowFrame::platform_frame`,
  `docs/adr/0334-windows-bar-in-uwuis-layout-dwms-frame-kept-windows-caption-the-point-asked-of-the-host-m6d7e2c-cut-in-two.md`).
  The frame decides the window's shape (`Ui::window_shape`), which the host gives the platform:
  margins around the window within the target's image, from the frame's tokens
  (`host::WINDOW_TOKENS`, which a host declares), holding its shadow and the edges that resize it,
  points beyond their reach let through, the reach told with the margins (`WindowShape::reach`),
  which a host gives the platform as the window's input region; its four corners rounded; none of either while it is
  maximized or fills its display, none on a tiled side, none in a *solid frame*, which the host
  asks (`WindowFrame::solid`) or the user's less transparency
  (`Preferences::reduced_transparency`), resized then by a band of the window's own pixels. The
  program's roots lie in the content area, the window's rect less the bar; its layers within the
  window's rect, a floating panel and the notifications in the content area; a frame's display list
  draws the window first (`DisplayList::window`), its shadow in the margins alone, everything else
  kept within it
  (`docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md`). Each root
  draws on its target (`RootSettings::target`), a layer on its root's; each target keeps its own
  input and outputs; what names no element follows the active target, that of the last key or
  button or of the window's focus (`Ui::active_target`)
  (`docs/adr/0256-each-root-on-its-target-each-target-its-input-the-active-target-m6d5c3-cut-in-two.md`).
  The host gives each target its image's size in physical pixels and its scale
  (`host::TargetSize`, `Ui::set_target_size`), at every change; a size given again unchanged does
  nothing, a window without area gives none and keeps its last, a target never given one lays out
  at a pixel. Every root that is no layer fills its target's content area, below the bar of the
  window's frame where uwui draws one; one over another takes the pointer
  where it acts, a press, the wheel or a drop, and lets it through elsewhere
  (`docs/adr/0268-each-target-its-size-from-its-host-a-root-fills-it-stacked-roots-take-where-they-act.md`).
  Each target draws its own frame (`Ui::frame(target)`), at its own time, and asks for it when it
  changes (`docs/adr/0258-each-target-its-frame-and-its-time-a-change-asks-for-its-targets-frame.md`). With the feature `test-input`, which tests
  and benchmarks turn on, `host::Person` gives a person's input at no time of its own. `Ui` turns
  the input into `action::Action`s: a button pressed, an intent of navigation, an
  action of the program's to run. The program reads them from a queue (`Ui::take_actions`); an agent sends
  them (`Ui::act`). Each carries its origin (`action::Origin`): the person, or an agent by the
  number of its session, which what follows from an action keeps, a field's commit after an
  agent's `Accept` an agent's. While the person types in a field (`Ui::typing_in`), no agent acts on
  its window but to scroll it, nor takes its focus. The interface moves the focus itself, by Tab in the order of the tree and by the
  arrows to the nearest element on screen, within its scope, and by F6 from one root to the next,
  and from one pane to the next within a root (`Element::pane`,
  [ADR-0172](../../docs/adr/0172-regions-of-tabs.md)); a
  focus that a press of the pointer gave to anything but a field leaves the keys to the program, and
  a game keeps Tab until its interface holds a focus (`Ui::set_tab_enters`,
  [ADR-0153](../../docs/adr/0153-tab-and-f6-in-a-games-interface.md)); a root may be a popup at a
  place of its own, or modal, keeping its target's input and focus while it is open. A root may be
  the *person's root*, the person's alone (`RootSettings::person`): it stands above the program's
  roots, no agent's action acts on it or moves the focus into it or out of it, the person's Tab
  reaches it after the program's roots, a modal one gives none of its buttons the focus as it opens,
  Tab reaching its first button first, and its elements take no action in the half second after its
  first frame or its window's focus (`PERSON_ROOT_DELAY`), a modal one's buttons disabled meanwhile,
  `Ui::next_frame_due` asking for the frame that enables them, while what takes a right away from an
  agent in the mark acts at the click that brings its window forward; `Ui::asks_person` says whether
  a modal one stands on a
  target. The person's actions on it are its host's (`Ui::take_person_actions`), never in the
  program's queue. `Ui::frame` leaves these roots out of the list that it gives; the host draws them
  from `Ui::person_frame` over the image, once an agent's captures read it, kept within the window's
  rounded shape (`DisplayList::keep_within`)
  ([ADR-0321](../../docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md),
  [ADR-0333](../../docs/adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md),
  [ADR-0336](../../docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)). An element
  of the program's may ask something of the person alone too (`Element::guarded`): no agent acts on
  it, on what it holds or on the layers opened from them, nor moves the focus into it, and it takes no press in the half second after
  it showed, moved, asked for another answer, its window took the focus, what covered it moved or
  went, or a layer of its window closed, nor one begun before, nor a key held
  ([ADR-0377](../../docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md)). An element's
  description, its tooltip, and whether a press opens a layer beside it, are part of what it means.
- `declaration::Declaration` declares an action of the program's once: its name, its label, what it
  does, its typed parameters, its family, whether agents may run it, and whether undo takes it back.
  `declaration::Actions` checks the set, and alone makes a `declaration::Call`; `Ui::set_actions`
  gives it to the interface, whose shortcuts, palette, menus, buttons (`Element::runs`) and
  notifications run calls, which the program reads as `action::ActionKind::Run`. An action asks the
  person until it is declared for agents: no agent runs it, by its name nor through what shows it,
  nor puts it under the person's next key, the focus keeping who gave it, and what a program does for
  an agent it does within `Ui::as_origin`. `Ui::set_unavailable` greys what runs an action that cannot run now. Undo is the
  program's: uwui keeps no history
  ([ADR-0382](../../docs/adr/0382-the-declared-action-its-names-text-and-typed-parameters-asked-of-the-person-by-default.md)).
- `shortcuts::Shortcuts` is a table of shortcuts, a document of KDL: chords of the keys' meaning
  that name declared actions, in scopes, the classes of the elements around the focus;
  `Ui::set_shortcuts` takes them, after `Ui::set_actions`, and refuses one that names none.
  What a button of the mouse does is a gesture, named by `Ui::set_gestures`. A chord's `Primary` is Ctrl, or ⌘ on macOS, after the platform that the interface
  follows (`shortcuts::Platform`, `Ui::set_platform`), which a field's keys follow too; a menu
  shows a chord as that platform writes it, as `shortcuts::shown` writes one for a hint. A chord may name a button of the mouse, whose command the program reads,
  `Ui::button_command`, as the editor reads which button orbits its viewport
  (`docs/adr/0160-two-viewports-and-blenders-way.md`). Its errors, as the style sheets' and
  themes', are `DocumentErrors`.
- Each document, a theme, a style sheet, a table of shortcuts or a dock's layout, starts with the
  version of its format, `version 1` (`theme::Theme::VERSION`, `theme::StyleSheet::VERSION`,
  `shortcuts::Shortcuts::VERSION`, `dock::VERSION`). A theme, a sheet or a table without it reads
  as version 1, the format of before the versions; one of a later version is refused whole, its
  error naming both versions and keeping the later (`DocumentError::later`), so that a program
  never writes over what a later program wrote. A change of the meaning of a theme, a sheet or a
  table is a new version, migrated as it is read; each version's fixture, in `tests/versions`, stays
  read by every later reader, as `tests/versions/1.expected` records
  (`docs/adr/0286-every-document-of-uwui-versioned-as-dock-layouts-are.md`). A layout's format
  follows its own rule (`docs/adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md`).
- A field (`Element::text_field`, `Element::text_area`, `Element::number_field`) keeps what the
  user types, selects with the keys and the pointer, undoes, copies and pastes through the host's
  clipboard, which the program writes and reads too (`Ui::write_clipboard`, `Ui::read_clipboard`,
  its answer an `action::ActionKind::ClipboardText`), and composes through an input
  method (`host::Input::InputMethod`), what is composed kept as typed when the focus leaves; its
  text is laid out as a label's, parley moving its selection. The program reads it as actions, changed and committed (`action::FieldValue`). A
  field that the program removes, or makes another kind, while it holds what the user typed, gives
  that text as committed; `Ui::restore_typed` gives a field what the user typed in another, as
  theirs. A field of a secret (`Element::secret_field`), as a password, draws one `tree::MASK` for
  each character, copies, cuts and undoes nothing, answers the host's questions with nothing, and
  is read by screen readers as `Role::PasswordInput`, its value the mask, and by agents without a
  value or a value to set ([ADR-0319](../../docs/adr/0319-m6d9a3a-cut-in-two-a-secret-field-drawn-masked-and-read-by-no-one-typing-kept-as-the-interface-changes.md)).
- A surface (`Element::surface`) shows an image that the program draws, an editor's viewport, and
  gives the program the pointer over it as actions (`action::SurfaceInput`): a button pressed over
  it holds the pointer until it is let go, and the keys without Control, Alt or Super reach the
  program meanwhile ([ADR-0158](../../docs/adr/0158-the-viewport.md)).
- Widgets, each an element kind that keeps its state in the tree: check boxes
  (`Element::check_box`) and sliders (`Element::slider`), whose values the program reads as
  actions, changed and committed (`action::FieldValue`), the program's value replacing the user's
  only when it changes; sections that fold what they hold (`Element::section`, `Ui::set_open`); bars
  of tabs (`Element::tab_bar`, `Element::tab`), whose choice runs again the builder that shows its
  panel (`Children::chosen`); two panels and the handle between them (`Element::split`); a
  splitter between two children of a box (`Element::splitter`), which holds no share of its own:
  the program reads the share that the user gives the first as actions and gives it back; and the
  scroll bars of a box that scrolls and of a list. Their parts apart from their box take the style's
  `control` part (`style::ControlStyle`), and rules select them by the states `Checked`, `Expanded`
  and `Selected`.
- `dock`, docking ([ADR-0172](../../docs/adr/0172-regions-of-tabs.md),
  [ADR-0174](../../docs/adr/0174-layouts-kept-floating-panels-and-closed-panels.md)): a program's
  panels laid out in a `dock::Layout`, splits of any number of children, each with its share,
  stacks of tabs, and panels that float, any of them closed and keeping its place; normalized after
  each edit, and fitted to the program's panels (`Layout::fit`). A program keeps a layout as a
  document of KDL, its version first, which `dock::write` writes and `dock::read` reads, leniently
  or strictly, a later version left unread
  ([ADR-0241](../../docs/adr/0241-every-document-of-uwui-in-kdl-read-by-its-own-reader.md)). A `dock::Dock`
  builds it into the program's tree, each stack a pane of tabs over the chosen panel's slot, which
  the program fills (`Dock::slot`), a splitter between each two children of a split that show, and
  each floating panel in a floating layer; it takes its splitters' actions and its floating
  panels' places, reads the tabs chosen, moves a panel into another stack, to an edge of the window
  or afloat (`Dock::move_panel`), closes it and shows it again where it was (`Dock::close`,
  `Dock::show`), and tells the program when the layout settled (`Dock::take_changed`).
- Layers (`docs/adr/0150-layers.md`): roots over the others that the interface places
  (`Ui::open_layer`, `tree::Layer`, `tree::Place`), beside an element, at a point or floating, kept
  within the window, closed as the user leaves them, which the program reads
  (`action::ActionKind::Dismissed`); a modal layer's root, of the class `modal`, lays the backdrop
  that its style gives (`style::PaintStyle::backdrop`) over the window below it, as the prompt of
  the person's root does, which the editor's look dims
  (`docs/adr/0157-dialogs-the-cursor-held-and-the-gpus-identity.md`). Menus (`Element::menu`, `Element::menu_item`, `tree::ItemMark`)
  and a bar of menus (`Element::menu_bar`) that the keys move through, whose items' presses the
  program reads to open their submenus or do their commands; context menus that the pointer's second
  button and Shift+F10 ask for (`action::ActionKind::ContextMenu`); lists to choose from
  (`Element::choice`), which open their own list and give their choice as a value
  (`action::FieldValue::Chosen`, `Ui::chosen`); tooltips (`Element::tooltip`), shown once the
  pointer rests on the host's clock; floating panels (`Element::floating_panel`), which move
  and size their layer (`Ui::layer_place`, `Ui::set_layer_place`), and tell the program where the
  pointer let them go (`action::ActionKind::Placed`). A style's `icons`
  (`style::Icons`) name the glyphs of a font that controls draw in place of their shapes.
- Rich fields (`docs/adr/0151-rich-widgets.md`): a field's placeholder (`Element::placeholder`),
  buttons that toggle (`Element::toggle_button`), controls of segments (`Element::segments`), bars
  of progress (`Element::progress`), a tab's count (`Element::counted_tab`), fields of search
  (`Element::search_field`), a field of numbers' prefix, which the pointer drags
  (`Element::prefix`), its units, which it converts as they are typed (`Element::units`,
  `tree::Units`), and the expressions that it reads; the box of a section's header
  (`Element::section_header`); tooltips of a title and a text (`Element::help`, `tree::Tooltip`).
- What the editor tells and finds (`docs/adr/0151-rich-widgets.md`): notifications stacked at
  the bottom end of the window that the person used last, the active target's
  (`Ui::notify`, `tree::Notification`); the palette of commands, which
  finds a program's actions by their labels, scrolling past what the window's height holds, and runs
  the chosen one (`Ui::open_palette`; `Ui::open_palette_of` for calls that the program makes); the sheet of
  shortcuts
  (`Ui::open_shortcut_sheet`); a command's chord and the shortcuts by scope (`Ui::command_chord`,
  `Ui::shortcuts`).
- What the dev overlay's editors of reflected values need
  (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`): sliders on a logarithmic scale and
  from high to low (`Element::logarithmic`, `Element::reversed`), options of a list to choose from
  that are disabled or carry help (`tree::ChoiceOption`), and fields of numbers that the program
  holds in an `f32` (`Element::single_precision`); color wells (`Element::color_well`), whose
  picker, a layer of their own, holds a square of saturation and value, strips of hue and alpha,
  the channels and the hexadecimal code, the program reading the color as a value
  (`action::FieldValue::Color`, `Ui::color`); boxes filled with a gradient in the display list
  (`display::GradientPrimitive`).
- `look`, built only with the feature `editor-look`, is the editor's look, made for the editor and
  the dev overlay, and drawn by the dev overlay (`slime-devui`) and the `widgets` example: its
  fonts, Geist and Geist Mono, and Lucide's icons (`look::register_fonts`, `look::icon`), its style
  sheet (`look::style_sheet`), and its themes, stacked: a base of scales, a theme of colors, dark,
  light or high contrast, and a compact one (`look::themes`, `look::Colors`, `look::Density`). Its
  files are in [`look/`](look/README.md), with the fonts' licenses, which a program that builds them
  in ships beside it.
- `Ui::meaning` says what the tree means, made when asked: each element drawn that means something,
  its `tree::Role`, named as AccessKit names roles, its name, its value, a field's, a slider's, two
  panels' or a splitter's share, a list to choose from's option, a color well's code or a bar of
  progress's share, its states, the `tree::ElementAction`s that an agent can do to it now, the part
  of it that shows and its path, the key of its root then its own keys, `editor/window/menus/File`,
  which `Ui::element_by_path` reads back; the interface's own layers are named `palette`,
  `shortcuts`, `tooltip`, `notifications`, `choices` and `colors`, and a key that an open root holds
  gets a variant, `menu-2` (`docs/adr/0156-the-editors-window-and-its-operations.md`). A box that
  only lays others out means nothing; a builder gives an element its role and its name
  (`Element::role`, `Element::named`), and an item of a tree its level and whether it opens
  (`Element::level`, `Element::expandable`, `docs/adr/0167-the-hierarchy.md`): a tree is a list
  whose rows its program flattens, given the role `Role::Tree`. `Ui::show_row` scrolls a list so
  that a row shows, by its number, built or not, and `Ui::scroll_into_view` scrolls the boxes around
  an element so that it shows, as the focus that the keys move is. `Ui::set_value` gives a field a
  value, as a person who replaced its text and committed would, and a slider, two panels, a
  splitter, a list to choose from or a color well theirs.
- An element made draggable (`Element::draggable`), pressed and moved past a few pixels, is
  dragged onto the elements made targets of drops (`Element::drop_target`): `Ui::dragging` says
  which target lies under the pointer and where in it, from its top to its bottom, which the program
  shows, and a release over it gives the target `ActionKind::Dropped`; Escape gives the drag up.
  Agents drop through `Ui::drop` (`docs/adr/0168-rearranging-the-hierarchy.md`).
- Each reader of that meaning, a screen reader's window, follows its own changes (the waits on
  one target's elements hold a reader of their own, below): `Ui::add_meaning_reader(target)` gives one, and `Ui::take_meaning_changes(reader,
  whole)` what changed in its target's tree since it last took them, as a screen reader's adapter
  sends it (`tree::MeaningChanges`): each element marked as its meaning changes, named by a number
  that no other element is ever given, with the elements that mean something nearest below it, and
  a field's text by runs, which screen readers move through by characters, words and lines
  (`Ui::field_runs`, `Ui::select_text`); the target's top and its own focus. A modal root makes
  its own target's changes whole, but those of a reader for waits (`agents::Waits`). `uwui-accesskit` translates them into AccessKit's tree
  (`docs/adr/0261-each-reader-of-meaning-its-changes-each-target-its-tree-no-number-on-a-screen-readers-action-m6d5d-cut-in-two.md`).
- `style::Style` is an element's style, typed, in logical pixels: its layout, CSS's flexbox and
  grid properties with start and end sides, its paint, a box's fill, border, corners and shadow,
  and its text; a style sheet's rules set its parts through the declarations that
  `uwui-macros` derives, and the code that reads them.
- `text::Fonts` holds the fonts that text is laid out with: those registered from their bytes,
  named by their families in a style's stack, and the system's where a program asks for them, as
  the editor will, the font found for a writing system named for it from then on. A game draws
  with the fonts it ships, never the system's.
- `Fonts::lay_out` lays a text out in a `text::TextStyle` and a box, `text::TextBounds`: shaped,
  put in the order of its directions, broken into lines, aligned, and cut with an ellipsis when
  the box holds fewer lines than the text. The `text::TextLayout` gives its lines and its glyph
  runs, the cluster under a point, the position nearest it, carets and the rectangles of a
  selection.
- `text::GlyphRasterizer` draws a glyph's image, coverage or color, from the `text::GlyphKey` that
  a placed glyph carries: its face, size and position between two pixels.
- `text::TextCache` keeps laid-out text from one frame to the next within a budget of memory, and
  gives it shared, `Arc<TextLayout>`, so that a display list holds it without copying it.
- `display::DisplayList` is what an interface draws in a frame, as owned data: boxes, the shadows
  that boxes cast, boxes filled with a gradient, texts laid out and parts of images, which it names
  by keys (`display::ImageKey`) that the program drawing it resolves, each with its clip, its
  transform, the identity until uwui's first stage, and its layer, the root's until Stage 7.
  `uwui-render` draws it through its canvas.
- `Rect` is the rectangle the framework speaks in, by its top left corner and its size, as
  `uwui-render`'s canvas gives its own.
- `agents::actions`, with the same feature, answers the family of the declared actions,
  `uwui_agent::actions`: an interface's own (`agents::actions::answer`), whose run joins the program's
  queue as a person's does, or those of a program that runs without one and tells what came of each,
  from the `Offer` that it makes (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`).
- `agents`, built only with the feature `agents`, answers the interface's family of uwui's core for
  agents, whose messages `uwui_agent::interface` holds
  (`docs/adr/0259-the-interfaces-family-in-uwui-agent-answered-by-uwui-an-elements-style-by-its-own-request.md`).
  It serves nothing by itself: a host gives it each request with the `Ui` that answers and the
  number of the agent's session (`agents::answer`), with the most that a page holds and the time
  that it may take, and asks
  which pixels of a target's image an element covers once that image is drawn (`agents::shown`).
  It lists elements by pages, each with its target, their long texts cut
  (`docs/adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md`):
  its cursor holds where the walk of the tree stands, each element from the root down by its id
  with its next sibling's, the roots in the order of their numbers, and a page resumes after each
  element where it stands now, at an element gone at its next sibling of then
  (`docs/adr/0263-the-cursor-of-elements-anchored-on-its-next-sibling-what-a-list-may-skip-the-slots-read.md`);
  a cursor of another interface (`Ui::number_in_process`) is stale. It
  reads a pixel on the target
  that the request names, or on the active target; acts as a person's input would; and gives the
  places of the calls that wrote an element's own style, each with the fields, states and tokens
  that it wrote (`OwnStyle::places`). It keeps *waits on elements* across frames
  (`agents::Waits`): a condition on a target's elements, a role, a text that the name holds,
  states that hold or not, present or absent, met at once when it holds, else checked after each
  of the target's frames (`Waits::check`) on the elements that changed alone, through one reader
  of meaning for waits of each target, which takes no element that only moved and no modal root's
  whole changes, and each removed element; each wait keeps the elements that it matched, and a
  check counts the elements that it read (`WaitCheck::visited`)
  (`docs/adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md`).
  A wait may follow what changed since an answer before, from the numbers of the elements that it
  gave, its *seen* elements; a wait, or a check, while its target holds a change not yet framed
  reads nothing until the check after that frame. A host that holds the family's waits reads each
  `interface/wait` into its `Waits` (`agents::wait`), which answers it at once or holds it, and
  answers each wait that a check gives met (`agents::met`); `agents::answer` refuses a wait, which
  it holds nowhere. The wait's `after` is a handle written as a cursor is, bound to its process,
  its interface and its condition, which holds the numbers of the elements seen and their sum
  (`docs/adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md`).
  No agent reaches the person's roots: it lists, finds at a pixel, waits on, captures and styles
  none of their elements, which it is told are no element, and while one is modal on a target it
  acts on nothing there. `agents::consent` holds the two that a host shows
  ([ADR-0321](../../docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)):
  the *prompt* (`Prompt`), modal, which asks the person whether an agent may drive the program,
  naming it and its client as they name themselves and the executable as the system does, with
  *Refuse*, *Allow this time* and *Always allow this agent*, in that order, and what the agent may
  do, *Look*, chosen beforehand, or *Act*, which Tab reaches after them; and the *mark* (`Mark`),
  which names each agent attached while one is, numbered where two give one name, with its level,
  which the person changes there, *asked to act* beside one refused for its level, *Detach*, and
  *Forget this agent* for one granted always
  ([ADR-0360](../../docs/adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).
  Each reads a person's press of its buttons and choice of a level alone, which the host takes
  (`Prompt::answer`, `Mark::answer`); names are shown cut and
  cleaned of what controls lines and directions (`consent::shown_name`). `consent::Person` is what a host holds of both: it shows the
  prompt on the window that the person used last and a mark on each window, and gives the person's
  decisions, which the host hands to its channel. Their own styles alone lay them out and draw them,
  in nine tokens that the core declares with the feature, `consent::AGENTS_PANEL` and those beside
  it, which a look gives; a program's rules give them their fonts and nothing else
  ([ADR-0336](../../docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md)).
  A build for shipping leaves the feature out.

## Depends on

parley, fontique and swash, the text; taffy, the tree's flexbox and grid, run through its traits on
the tree's arena; their types stay inside the crate (`docs/adr/0132-the-engines-ui-framework.md`).
icu_properties, for the writing system of a character; `slime-color`, the colors of the styles and
the display list; `uwui-kdl`, the reader of its documents in KDL, its themes, style sheets,
tables of shortcuts and docks' layouts, and the writer of their values; `uwui-macros`, the
derives of the styles' declarations and of their readers
(`docs/adr/0229-styles-typed-as-declarations.md`); `uwui-types`, the input
and the times that a host gives, which it gives again as `uwui::input` and `uwui::time`; thiserror and
tracing; with the feature `agents`, `uwui-agent`, the messages of the interface's family. No other
engine crate: text is laid out and rasterized on the CPU, `uwui-render` draws the display list, a
program reads the cooked documents, and the window's input reaches the interface through the
program.

## Must not

- Use a GPU, a window or the platform's events: the framework runs headless, in tests and on
  servers, and what it draws leaves it as data.
- Find a font by fallback where a stack can name it: the system's fallback costs up to a hundred
  times more than a font named (`docs/adr/0133-font-files-under-the-open-font-license.md`).
- Show parley's, fontique's, swash's or taffy's types in its API, nor depend on AccessKit:
  `uwui-accesskit` translates the tree's meaning into AccessKit's (`docs/adr/0146-screen-readers.md`).
