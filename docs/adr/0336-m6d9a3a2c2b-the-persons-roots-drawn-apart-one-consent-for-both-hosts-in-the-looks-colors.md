# 0336. M6d.9a3a2c2b: the person's roots drawn apart, one consent for both hosts, in the look's colors

- Status: Accepted; superseded in part by
  [0360](0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)
  (the colors that the look gives)
- Date: 2026-12-24

## Context

M6d.9a3a2c2b, "uwui's desktop host serves agents"
([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3a2c2b--uwuis-desktop-host-serves-agents)), is the second half of
what [ADR-0333](0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md)
cut in two. That ADR and [ADR-0321](0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md)
decide what consent is: a door closed by default, a *prompt* that asks the person about one agent at
a time, a *mark* that names the agents attached, grants. Read in the repository at its start:

- The prompt and the mark are roots of the interface (`RootSettings::person`), drawn in the same
  display list as the program's: an agent that captures the engine's window sees the mark.
- What to show and what an answer does live in `slime-app`, some 200 lines that a second host would
  write again, over the types of `uwui-channel`'s listener.
- Neither has a style of its own but its layout: under an application's own style sheet, or none, a
  prompt is drawn as that sheet draws any label and button, or without a panel.
- `uwui-channel` serves whatever families its host gives it (`Families`); only the engine gives any.
- An application on uwui alone has no store of images to copy a window's from, and no tool starts
  one with a token.

## Decision

**The person's roots are drawn apart.** `Ui::frame` gives a list without them, `Ui::person_frame`
the list that they draw, none when no such root stands on the target. A host draws the first,
answers the captures that wait from the image, then draws the second over it, in a pass of its own,
before it presents the image. The second list is kept within the window's rounded shape where uwui
draws the window's frame (`DisplayList::keep_within`). While the prompt shows, a host still refuses
captures, as ADR-0333 decides: an agent waits for the person before it reads anything new.

**One consent for both hosts.** `uwui::agents::consent::Person` shows the prompt and the marks and
reads the person's presses; it gives decisions, `uwui_agent::Decision`, plain data that the host
hands to `Listener::decide`. uwui still depends on no carrier, and the carrier on no interface. The
prompt opens on the window that the person used last, and a mark stands on every window: the person
sees who drives the program wherever they look.

**The prompt and the mark have colors of their own, which the look gives.** The core declares, with
its feature `agents`, eight tokens, `agents_panel`, `agents_border`, `agents_text`, `agents_muted`,
`agents_button`, `agents_button_hover`, `agents_focus` and `agents_backdrop`; the editor's look gives them from its
palette. Themes that lack one leave them all to their fallbacks: light text on a dark opaque panel,
chosen together to stay legible.

**A program's rules give the person's roots their fonts and nothing else.** The cascade passes over
every other declaration of a rule for an element of a person's root: its own style alone lays it out
and draws it, so that no rule of the program's recolors, fades, moves or hides a question about the
person's machine, nor makes the mark cover the program. The fonts of the rules come first, then every
family registered: a program that gives its labels no font shows a prompt with words.

**The prompt fits the window.** Its texts scroll in the height that its buttons leave, and its
buttons take lines of their own in a narrow window, *Refuse* first and the last to be cut. It
stands above the mark, whichever came first.

**`uwui_channel::Interface` is the family of a program on uwui alone.** The rounds in which a host
takes its connections' requests within a budget of time, first the engine's, move beside it
(`in_rounds`, `within`, `busy`), so that both hosts share them.

**`uwui-desktop` serves it behind its feature `agents`,** off by default: a program built without it
holds no channel at all, and nothing in it changes.

- It listens where the person turned listening on: `UWUI_AGENTS=listen` as the program starts, or
  the program's command, `Windows::listen_for_agents`.
- Its grants lie in the application's directory of the user's state directory, beside its crash
  directory; it is named to agents and to the person after its executable's file, as the engine's
  programs are.
- It takes the agents' requests after the person's input and before the application's step, 500 µs a
  turn at most past one of each connection, as the engine does.
- While the prompt shows, acts are refused on every window, not on the prompt's alone. The engine
  refuses them on the prompt's window, with an agent's keys, captures and minimizing of that window.
- A wait on a window is refused once the window closes, and answered busy past what a connection may
  hold (`MAX_WAITS`).
- Captures are refused, with the reason.

**The engine draws the person's roots in every build.** `RootSettings::person` is public, without the
feature `development`: a game that adds such a root sees it drawn.

## Alternatives considered

- **The mark hidden for the frame that is captured**: no second list, but the person's window would
  blink at each capture, and an agent that captures without end would keep the mark away.
- **The captured part drawn again without the mark**: a second drawing of the whole interface for
  each capture, against a small pass while an agent is attached.
- **A flag on each primitive of one list**: the renderer would have to stop midway for the host to
  copy the image, which its merged draws do not allow.
- **A trait of the host's channel in `uwui`**, called by the prompt: a layer more, and the
  interface borrowed while the channel works. Plain decisions need neither.
- **Each host its own consent**: two copies of the code that guards the person.
- **The tokens' fallbacks the core's roles**: an application's theme would color the prompt without
  asking for it, but a role read alone may leave light text on a light panel, as roles are chosen
  for the program's own backgrounds.
- **Every field of paint written again by the prompt's own styles, in every state**, over the
  program's rules: a field that a style gains later would leak, and a rule that names a state passes
  over an own style.
- **Fixed colors**: always legible, but no look could match them.
- **The editor's style sheet alone styling them**: an application with a sheet of its own would show
  a bare prompt.
- **The feature on by default in `uwui-desktop`**: a channel in every application, asked for or not,
  and a dozen crates more for a program that never listens.
- **Starting an application by a tool with a token**, as `slime-mcp` starts a game: nothing starts one
  today; left to the MCP library of uwui's first stage.
- **Captures served now**: the host would copy its window's image back from the GPU, a path that it
  has nowhere else. The interface's family reads and drives the application without it.

## Consequences

- An agent's capture never shows the person's roots. The person's screen does; a program that
  records the screen through the system records them.
- A frame with a prompt or a mark costs one pass and one submission more; without one, nothing. The
  engine also makes a second renderer, its pipelines and its atlas, at the first frame that shows
  one, and drops it with the last.
- A host of uwui that does not draw `Ui::person_frame` shows no prompt: its `Ui::frame` alone is no
  longer everything. `uwui-render` draws either list; `Listener::set_marked` is where a host says that
  it shows them.
- A look dresses the prompt and the mark by its tokens and its fonts alone: another radius or another
  size of text is uwui's to change. The user's size of text scales theirs, as every text.
- A program that hides the prompt from its person by its code cannot be kept from it: it runs as the
  person.
- Eight tokens more in a look that wants to dress them; the themes that lack them are warned of each
  once, as for every declared token.
- Captures of an application on uwui alone, and a tool that starts it, are debt
  ([`debt.md`](../debt.md)).

## Validation and reconsideration

- `slime-app` reads the image that a frame renders, where the mark lies and nowhere else, and
  `slime-mcp`'s `attach` test finds two captures of the window alike under two different marks.
- `uwui` draws the prompt and the mark under rules that set each kind of field, paint, text, layout,
  control and transition, on each kind that they are made of, and measures the contrast of their words in each look and in the
  fallbacks.
- An agent attaches to the `application` example after the person's click in a headless Yuna
  (`uwui-desktop`'s `rest` test) and on Windows' CI (its `windows` test).
- Reconsidered when a host cannot draw twice into its image, or when uwui's first stage gives the
  hosts an interface of their own, which may take `Ui::person_frame` and `Ui::take_person_actions`
  from the program's reach.
