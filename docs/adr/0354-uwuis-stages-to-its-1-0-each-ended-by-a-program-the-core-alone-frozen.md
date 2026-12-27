# 0354. uwui's stages to its 1.0, each ended by a program; the core alone frozen

- Status: Accepted; supersedes in part [0190](0190-uwuis-requirements.md) (the order of uwui's
  stages, and what its 1.0 promises to keep), [0206](0206-slatty-ported-again-the-daw-later.md) (the
  programs of the first stage and their order),
  [0209](0209-platforms-the-editor-and-agents.md) (when games' interfaces on uwui's core are
  confirmed), [0234](0234-uwuis-colour-model-before-its-api-is-stable.md) (when the colour model comes),
  [0235](0235-content-from-outside-the-tree.md) (when content from outside comes),
  [0236](0236-one-trial-of-content-from-outside-for-aerith-and-magnolia.md) (when its trial comes and
  what it holds; the fifth screen of reference),
  [0300](0300-m6d10-cut-in-two-what-the-move-needs-before-it-uwuis-first-stage-planned-after.md) (what
  is left to M6d.10b) and
  [0345](0345-the-engines-runtime-beside-uwuis-stages-its-design-and-a-trial-first.md) (which stage of
  uwui's each part of the engine waits for); superseded in part by
  [0399](0399-pluto-on-its-three-platforms-before-the-engines-editor-and-yuna-move-onto-uwui.md) (the order of uwui's
  stages, what each holds, Stage 1's end, what the engine's panels wait for, when Yuna's interface comes) and
  [0407](0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md) (which crates the 1.0 freezes)
- Date: 2026-12-24

## Context

uwui's first stage held the foundations and four programs at once, and a second one everything else:
neither could be closed on one thing seen working. The engine's games wait for a gamepad, motion and
masks; its editor's panels wait for the element's contract alone.

94 milestones of Stage 6d were done in 48 days, several sessions at once: a pace measured, not
promised.

## Decision

The owner's decisions of 2026-12-24. **A stage ends when a program runs on it.** The common base comes
first, then a game's interface and the owner's programs, before anything is frozen. Sizes are
estimates in milestones, a program's own port apart.

| Stage | What it is | It ends when | Size |
|---|---|---|---|
| 1 | Writing an application | the engine's editor runs whole on it, and one value changed draws one element again | 16 |
| — | uwui hosted by Yuna | the choice of what to share, Yuna's first interface, shows in Yuna on the GPU that it lends | 3 |
| 2 | A game's interface | a HUD and a pause menu are driven by a gamepad alone within their budgets, and the owner judges the menu | 29 |
| — | Two trials, thrown away | each has its report: a plane under glass; uwui on an Android phone | 4 |
| 3 | Slatty | the owner's launcher runs on uwui, on Linux and Windows, at least as well as today | 12 |
| 4 | Pluto on the desktop, begun beside Stage 3 | its native client holds no egui, at least as good as today | 10 |
| 5 | Pluto on Android phones | it is at least as good as its Kotlin application on each figure | 12 |
| 6 | Opium on the desktop, then the 1.0 | Opium runs on it, and no program asked a break of the core for four weeks | 8 |

What each holds is in [uwui's roadmap](https://github.com/Slime-Corp/uwui/blob/main/docs/ROADMAP.md#4-stages).

**Stage 2 in two halves:** the drawing and the motion, played by the keyboard on a scene that stands
for the game's; then the gamepad, several players and screens written in files
([ADR-0357](0357-screens-written-in-rust-in-files-for-games-interfaces-from-uwuis-second-stage.md)).
Its end confirms games' interfaces on uwui's core, or gives them a framework of their own (ADR-0209).
An inventory of 500 items by gamepad comes with Stage 3's grid, a dialogue with Stage 4's text.

**What the engine waits for.** Stage 6c's panels and the systems' panels wait for Stage 1 and the
editor's port. Games' interfaces, their HUD and pause menu wait for Stage 2. The engine never waits for
the 1.0. A visual timeline waits for its Stage 9b; from Stage 2, a motion's target has a name that
stays, and its time can be set from outside.

**Yuna.** What Yuna and uwui give each other, the GPU, images, clock and input, is written now, with
one test that both run, before Yuna builds its side (M2.11 of its plan); the code comes right after
Stage 1. Its rule is ADR-0266's: a failure of uwui never takes Yuna down.

**After the 1.0:** Hollow's surfaces, Amane serving meanwhile; content from outside as a plane, whose
trial alone comes before; Magnolia and Aerith, whose needs the core's shape is checked against. The
trial is a plane of video under glass on Linux: its parts in HDR and on the Pixel wait with HDR images
and Aerith.

**The colour model** gives Stage 1 its types and its one way to blend, so that no later screen breaks
the API. Live headroom, floats on demand, wide gamuts in themes and images come with HDR images.

**The fifth screen of reference** is open again, since Opium comes last: Stage 2's pause menu, or
Opium's song playing. The owner chooses at Stage 2's start.

**The 1.0 freezes the core alone,** the crate `uwui`: elements and their contract, state, tasks, text,
styles, focus and input, motion, roots with their clocks, and meaning. Semantic versioning holds from
then on. The renderer, the hosts and the components keep versions of their own and may still change.
Each program follows uwui by one exact commit
([ADR-0276](0276-the-engine-follows-uwui-by-one-exact-commit-until-its-1-0.md)).

**M6d.10b keeps** Stage 1's cut in milestones on E1's figures, and the rules of uwui's code. For
"uwui's first stage" in an older text, follow uwui's roadmap; Stage 1 where it says nothing.

## Alternatives considered

- **Opium first,** as ADR-0206's Opium, then the others: nothing to change, but its own look and shapes
  teach uwui less, and no program tries the gamepad.
- **Pluto first:** the owner's daily tool, but the largest port, long texts, a terminal and web pages at
  once, and nothing to see for long.
- **Slatty before games:** a finished program sooner, but gamepad, motion and blur shaped by a launcher,
  and the engine's menus later.
- **Yuna's hosted mode at once, code included,** or **after Stage 2:** an interface to write again, or a
  stand-in that Yuna refuses.
- **uwui whole frozen at the 1.0:** one promise, simple to state, but every button frozen too early, on
  a wgpu that breaks its own version several times a year.
- **Nothing frozen before the public launch:** free, but the engine's own 1.0 would stand on nothing.

## Consequences

- About 95 milestones, two of them the new machine's calibration and the programs measured again on
  it. A first plan said 60; its challenge showed what it had left out.
- Opium waits for the last stage; Slatty's and Opium's own plans, which say the reverse, change.
- The editor, 16,510 lines without comments, is ported in Stage 1; Slatty's interface holds 21,140.
- Two programs pull uwui at once in Stages 3 and 4: what only one asks stays in it
  ([ADR-0355](0355-a-heavy-component-built-by-the-program-that-asks-it-on-uwuis-public-contract.md)).

## Validation and reconsideration

Measured: the pace, and the lines of code. Estimated: every size. Not tried: two Vulkan users on the
one queue that RADV gives, uwui on the Pixel. Another order is justified if Stage 2's budgets fail on
the Steam Deck, or if a stage passes its size by half.
