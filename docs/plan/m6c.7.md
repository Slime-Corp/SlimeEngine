# M6c.7 — Build from a kit

After the editor's port onto uwui, since it draws panels. After [M6c.6b](m6c.6b.md).

- **Goal.** The user builds a level from a kit of prefabs found in an asset browser, cooked by the
  editor as its sources change, and `games/open-world`'s zone is made so.
- **Crates.** `slime-editor`, `slime-cook`, `slime-assets`, `slime-render`, `uwui-render`,
  `slime-platform`; `games/open-world`, its zone's Blender script, its tests and its save fixture.
- **Delivers.**
  - The asset browser: an index of the cooker's manifest and a scan of the sources, by folder and
    kind, with a search.
  - Thumbnails: a texture's small level of its KTX2, a mesh or a prefab drawn offscreen, a few a
    frame and only for the tiles that show, encoded as PNG with `Compression::Fast`, cached in the
    user's cache directory under the cooked file's name.
  - Assets dragged into a viewport; stamp mode, which may be cut; New level.
  - Cooking in the editor's process, at the background priority, with its progress, once two cooks
    in one process no longer share their temporary files (G49).
  - The tools' watch told of changes by notify 8.2.1, once polling's cost is measured on Windows;
    a scan again when its queue overflows; polling as its fallback.
  - Files dropped on Windows and X11 imported; the interface's images asked of the asset cache.
  - The zone's kit: its Blender script exports pieces of terrain and one prefab per variant of
    tree, rock and prop, with its collider; an agent converts the scatter into placements once,
    through the editor's operations; the zone's tests on the kit, and a new save fixture, which
    [ADR-0100](../adr/0100-updates-of-shipped-games.md) allows before the game's first release, said
    in the game's README.
  - In [`debt.md`](../debt.md): winit's drag and drop makes Windows' main thread a single-threaded COM
    apartment, which Stage 7's audio must not start as a multi-threaded one.
- **Done when.** Thumbnails found in the cache after a restart; tests of the watch: a file written,
  renamed and removed, and a queue that overflowed; an agent places an asset by its ID and cooks;
  the zone's tests pass on the kit, with the new fixture; CI is green.
- **How to test.** `cargo test -p slime-editor -p slime-cook -p slime-assets`;
  `scripts/fetch-assets.sh`;
  the zone's Blender script and the game's ignored tests, as `games/open-world`'s README gives
  them.
- **By hand.** The browser, its thumbnails and stamping, on Linux; G20, in
  [the list](../checks-by-hand.md).
- **Debt settled.** G16, G20 with the owner's check, G23, G49 to G53 and G56; the interface's images
  given by the program.
