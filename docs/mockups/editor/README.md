# The editor's look, drawn before it is built

A page that shows SlimeEngine's editor as it should look and be arranged, alive where that matters:
tiles open, close and are dragged, Play starts and stops, an agent's proposal is compared and kept.
The owner chose it on 2026-12-25 ([ADR-0374](../../adr/0374-the-editors-look-carbon-tiles-that-close-its-layouts-and-its-modes.md)).
No code of the editor or of uwui comes from here: whoever builds the look reads this file, then
[`look/values.css`](look/values.css).

The level, its figures, the console's lines and the agent's words are invented. The editor is drawn
well filled, as Stage 9b could leave it. **The page promises no feature**: the
[roadmap](../../ROADMAP.md) says what is built and when, and the button *Stages* of the page's bar
marks each part with its stage, or as an idea.

## Open it

```sh
python3 docs/mockups/editor/tools/serve.py   # then http://127.0.0.1:47311/docs/mockups/editor/
```

It needs Python and a recent browser, nothing else. The bar at the top is the page's own: it changes
the theme, the density, the window's size, the situation, the agent's state, and shows *Every state*,
a sheet of each part at rest, under the pointer, pressed, focused, chosen and off, and of what opens: menus,
choices, tooltips, dialogs, the color picker. The address keeps
what is shown; `bar=0` hides the page's bar.

| File | What it holds |
|---|---|
| [`look/values.css`](look/values.css) | Each colour of the three themes, each length that a density or the window's width changes, the tiles' sizes, the radii, the durations: the values' only home until the look's theme files exist |
| [`look/look.css`](look/look.css) | How each part uses them, and the lengths that belong to one part and never change |
| [`editor/window.js`](editor/window.js) | The window: tiles, layouts, the bar, the keys |
| [`editor/editors.js`](editor/editors.js), [`editor/agent.js`](editor/agent.js), [`editor/states.js`](editor/states.js) | What a tile shows; the agent's; what is empty, waits or fails |
| [`data.js`](data.js), [`kit.js`](kit.js), [`kit.css`](kit.css), `look/sheet.css` | The invented level, and the page itself |
| [`tools/contrast.py`](tools/contrast.py) | The contrasts of each theme, checked |
| `tools/icons.py`, `tools/thumbs.mjs` | What made `gen/lucide.js`, and the images of `assets/` but `yard.webp`, a crop of the editor's own image of reference, `examples/tests/reference/editor-window-scale-2.png` |

## What the look says

- **The level is the brightest thing.** The window is a near-black ground; panels are flat rounded
  *tiles* laid on it, a shade lighter, with a gap between them. A tile is a region of the editor's dock
  ([ADR-0172](../../adr/0172-regions-of-tabs.md)). No blur, no gradient, no shadow but under what
  floats.
- **A colour always means something**, and is never alone to say it: an icon or a word says it too.

| Colour | It says |
|---|---|
| Turquoise, the logo's | chosen, or changed from its prefab; the main button |
| Pink, the logo's | an agent did it, or proposes it |
| Green | it runs: the game, or the state that an animation is in |
| Amber | the game is paused; a warning; an agent that asks to act |
| Red | an error, a value refused; what records, while it does |
| Turquoise, ochre, violet icons | a family of things: levels and prefabs; lights; cameras, sounds and logic. Meshes stay grey. A kind that a plugin adds takes one of the three, or grey: it brings no colour |

- **Play colours its own controls, never the window.** While the game runs, its button turns green and
  says *Playing*; while it is paused, the button beside it turns amber and says *Paused*: whoever does not tell
  green from amber reads the word, on the button that is lit. The game's values, in the inspector, take the same
  colour. Neither the ground nor the view changes.
- **A thing is said once.** The bar has one sign that the game runs; a tab counts its errors only while
  another hides it; what is selected is counted from two. The mark of agents alone stays, whatever else names them.
- **What lies over the 3D view stays dark in the light theme**, since the image under it is the
  level's. uwui gives a theme to a whole window: there, these parts take tokens of their own.

## Rules of the parts

- **Text.** Geist, and Geist Mono for figures, paths and keys, with figures of one width. Weight 400,
  600 for a title or what is chosen. Names are written as in the engine (`base_color`), labels as a
  sentence. No capitals for style.
- **Icons.** Lucide, always at the size that its density gives; one that stands alone has a tooltip
  that names it and its key.
- **Shapes.** Four radii, from the inside out: within a control, a control, a tile or a group, what
  floats. Play alone is a full pill.
- **Buttons.** One main button at most in a group, turquoise; the others grey; a quiet one has no
  ground. The main one comes last; *Refuse* stands before *Allow* and *Keep* wherever an agent asks or proposes.
- **What is chosen** in a list has the turquoise wash and, at its start, a turquoise bar 2 px wide; an asset, a
  turquoise edge. The wash alone, about 1.3 to 1, would be missed.
- **Rows** (hierarchy, console, history) fill on hover. An eye and a lock show on hover, or stay while they are
  set. A warning and an error have their icon.
- **Fields** have no edge: a shade tells them from their panel. Under the pointer the shade lightens;
  while typed in, a turquoise edge; refused, a red edge and a line that says why. A field changed
  from its prefab has a turquoise dot, a bold label, and a button that reverts it; the menu of its label holds
  *Revert* and *Apply*, and the inspector's head both for the whole entity. Several values show as "—". One that
  the game drives has a thin edge, no ground, and cannot be typed in.
- **The game's side of the inspector**, during Play, is read and never typed in. A value that the game changed has a
  green edge and *Keep*, which makes it a step of the level; the rest goes with the game when it stops.
- **A search** opens under its tile's head, as wide as the tile; the head holds its icon alone where a field
  would be cut.
- **Vectors** give X, Y and Z their red, green and blue on the letter alone.
- **What floats**, a menu, the palette, a prompt, is lighter, edged, with a shadow. It closes on
  Escape or a press outside.
- **What is empty** says what would fill it. What waits shows nothing before 0.2 s, then the shape of
  what comes, or a bar with its share. What failed says what happened, what is safe, and gives a button.
- **Motion** only follows what the person did: a colour under the pointer, a tile that opens
  or closes. As a tile opens, the view's image is cropped, then drawn again once, at the end; as one closes, the
  view is drawn once at its final size, before the tile slides off it. With less motion asked, nothing moves.
  Nothing moves at rest, nor while something works: a text says for how long, one change a second.
- **Targets** are 24 px or more, pressed around what is drawn smaller: a tick box, the cross of a tab. In the
  compact density, rows and fields are 20 to 22 px.
- **High contrast** is black and white, with an edge around every part and a thicker ring of focus.

## The window

- **One bar** ([ADR-0376](../../adr/0376-one-bar-for-the-window-and-its-program-the-mark-of-agents-folded-in-it.md)):
  where uwui draws the window's bar (Windows, GNOME), its buttons stand at the end of the editor's, whose
  free places move the window; where the system draws one, the editor's stands under it. On macOS the menus
  go to the system's bar, once uwui puts a program's commands there. Until uwui can share its bar, the editor has
  two.
- **What it holds**: the logo, the menus (a single button under 1,700 px), the named layouts; Play, Pause,
  Step, Stop and the speeds in the middle; the mark of the agents attached, the search, the buttons that
  open and close the foot and the right, a map of every tile, and the agent. Where the layouts' names lack room,
  their icons stand alone but the shown one's; then the last go in a menu.
- **One tile has the keys**, the one pressed last or reached by F6: its name is bright and its icon turquoise,
  the others grey.
- **The sides keep their width and the foot its height**; the view takes the rest, and never less than 480 px.
- **A tile's head** holds its tabs, a menu that puts any editor in it, the tools of what it shows, and
  a cross that closes it. A tile closed gives its room to its neighbours and comes back with its tabs.
  A border dragged almost shut closes the tile. The last tile stays.
- **The status line** teaches the keys of what is under the pointer, then says what is not written, what
  is selected and whether everything is cooked.

## Agents

- **The agent spoken to** has a tile, a conversation
  ([ADR-0375](../../adr/0375-agents-spoken-to-in-the-editor-five-used-as-they-are-any-other-by-acp-the-engines-own-later.md)).
  A list at its foot chooses the agent: five are used as they are, Claude Code, Codex, Antigravity, OpenCode and
  Grok Build, and any other goes through ACP. The list says which are on the machine; nothing starts before one is
  chosen. Beside it, *Look*, it reads and proposes, or *Act*, it changes the level. Neither binds what it does on
  the machine, which the menu says.
- **While it works**, the button that sends stops it.
- **What it proposes** is drawn over the view, before and after compared by a border that the pointer drags;
  while the camera moves, the proposal alone is drawn. *Refuse* and *Keep* stand there, under the agent's name, and
  in the conversation, where a tick leaves a change out.
- **What it did** is a step of the history. *Back to before it* takes back the steps made since too, and says first
  how many, and how many are the person's.
- **A file of the open level written by another program**, an agent's own tools for one, is told at once over the
  view: *Take the file's*, or *Keep mine*, what is not taken set aside.
- **What it asks**, a command on the machine, shows its text whole, says that undo does not reach it, and
  has *Refuse* first. Whether it asks is by its own rules, not the editor's.
- **Every agent attached**, the tile's too, shows as a mark in the bar, and none when no agent is attached. For one:
  its name, as it gives it, and *looks*, *acts*, or *asks to act*, in amber. For several: how many. A press opens
  a panel: for each, *Look* or *Act*, *Detach*, and *Forget this agent* for one always allowed.
- **The prompt**, before an agent attaches, says its name, the program that connects, which the system
  gives and nobody chooses, and what it may do, *Look* beforehand. *Refuse*, then *Allow this time*, then *Always
  allow this agent*
  ([ADR-0360](../../adr/0360-the-person-chooses-look-or-act-a-lowering-kept-with-the-grant-a-detach-for-the-run-the-played-game-follows.md)).

## The layouts and the keys

| Layout | Large | At its foot | At its right |
|---|---|---|---|
| Level | the view | assets; console and history | hierarchy, inspector |
| Material | the graph | the view; assets and console | preview, inspector |
| Animation | the state machine | the clip; assets and console | preview, inspector |
| Sequence | the view, through the camera | the sequencer | hierarchy, inspector |
| Profile | the frames and their spans | GPU passes; memory and console | the frame chosen |

The state machine comes at Stage 9b; until then, Animation's large tile is the preview.

By the window's width, until the person moves a tile, a tab or a border; from then on the layout is theirs:

- **the right:** from 1,800 px, the hierarchy and the inspector are two columns, each at full height; narrower,
  one stands over the other;
- **the agent's tile:** from 1,500 px, a column of its own; narrower, a tab beside the inspector. While it is
  open, the hierarchy and the inspector need 2,200 px to stay two columns.

The keys that the page adds to today's (`crates/slime-editor/editor.keys.kdl`), Ctrl being ⌘ on macOS:

| Key | It |
|---|---|
| Ctrl K | opens the palette, as Ctrl Shift P does |
| Ctrl J, Ctrl B | opens or closes the foot, the right |
| Ctrl L | opens or closes the agent's tile |
| Ctrl Shift Enter | shows the tile that has the keys alone, or every tile again; Ctrl Space is the input methods' |
| Ctrl F | opens the search of the tile that has the keys |
| Escape | closes what floats, then leaves the view's mode, then the search, then the tile shown alone |

## What comes when

| Part | It needs |
|---|---|
| The themes, the densities, the tiles, the bar, the status line, the hierarchy, the inspector, the console, the history, the states | [M6c.L](../../plan/m6c.l.md), with the editor's port onto uwui; then Stage 6c's milestones that draw panels |
| One bar, the mark folded in it | uwui, which has neither; until then, two bars, and the mark over the content |
| Images whose corners are rounded | uwui, whose boxes alone are; until then, square corners within a tile's edge |
| Tiles that slide as they open or close | sizes that move, which uwui has for a section's height alone; until then they open at once |
| Sides that keep their width, a default with an arrangement for each width | uwui's dock, whose splits share by parts alone: M6c.L |
| The curves of the graphs, of the state machine and of the sequencer | uwui's paths, Stage 2; the engine's stages that bring these editors come later |
| Named layouts, the menu of modes of the view | Stage 7, once there are two of them |
| The agent's tile | just after 0.7, beside Stage 7: the editor on uwui, and proposals shown before they are applied ([M6d.9a3b3](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3b3--previews-in-the-editor)); words styled within a paragraph, uwui's Stage 4; the engine's own agent, one more choice in its list, Stage 11 |

What the engine asks of uwui for it is in [`uwui-needs.md`](../../uwui-needs.md).

## Checked, and not

- `tools/contrast.py` finds every pair of colours at the ratio that WCAG 2.2 asks, in the three
  themes, but one, by the owner's choice: a field's ground against its panel, about 1.1 to 1 where 3 to
  1 is asked (1.4.11). High contrast draws the edge that meets it.
- Targets are 24 px or more in the balanced density. The compact density's rows are 22 px and its fields 20,
  under the 24 px of 2.5.8.
- Nothing overflows at 1280, 1920 and 2560 px wide, in both densities.
- Not checked: text at 200 %, a screen reader, the cost in the editor itself, and anything of uwui.
