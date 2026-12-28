# Checks by hand

What only the owner can check: on their desktop, on a machine that no hosted runner gives, or by feel. The owner makes them together.
Those of uwui's `application` example run in a copy of [its repository](https://github.com/Slime-Corp/uwui).

A milestone adds its own once done. A check made leaves the list; what it found goes to a fix, or to [`debt.md`](debt.md). The game runs with `--new --save <a file of its
own>`. Once [M7.4](plan/m7.4.md) is done, a check that names *Hunna Wood* runs on `games/open-world`.

No virtual machine for Windows (the owner, 2026-12-24), but for the first measure below: hosted machines made its checks,
in [H1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#h1--windows-checks-by-hand-made-on-hosted-machines), which answers each card that
names one; the owner keeps what they cannot tell.

- **Frames just in time on Windows** (M6d.7c3b): on a graphics card, in the virtual machine that the
  owner offered on 2026-12-24 and starts alone, the other sessions' work pushed first.
  From the artifact `uwui-application-windows` of the last CI run of uwui's `main`, unpacked in one folder:
  `powershell -ExecutionPolicy Bypass -File windows-host-times.ps1`; its `times.txt` decides the default
  ([ADR-0341](adr/0341-windows-images-times-from-dxgis-statistics-borrowed-from-wgpu-just-in-time-asked-until-measured.md)).
- **A Windows PC with a graphics card, if any** (H1): speed and a real driver, reset by
  `dxcap -forcetdr`, sixteen passes to a submission included; the GPU chosen among several; raw motion
  and the cursor held; displays of two scales and rates, another GPU's included; Windows 11 itself,
  Win+V and Game Bar; Narrator on the editor's hierarchy, one title bar, a password never spelled; a
  sleep and a hibernation, their time in the log; a restart with the example open; a touch screen, a
  pen; the firewall as Play starts; how a resize looks, how the editor feels ([Checkpoint A](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6c.md#checkpoint-a--the-owner-tries-the-editor)).
- **Input methods on Windows 11** (M6d.8c), in uwui's `application` example: dictation; the touch
  keyboard's corrections; Bopomofo, left mid-word for another program and back; its window on a
  second screen of another scale.
- **Orca, Narrator** (M6d.8d), in that example.

- **An agent's proposal in the editor** (M6d.9a3b3): how *Keep*'s half second feels, whether the bar
  reads well at 4K on the graphics card, and what a screen reader says as a step is proposed.
- **The very modest laptop** (M6d.0c): its inventory lacks its display's size and rate, its storage and its Vulkan driver, which
  `nix-shell -p inxi pciutils vulkan-tools --run "inxi -GDz; vulkaninfo --summary"` and
  `niri msg outputs` give; then its measures, [E1b's](https://github.com/Slime-Corp/uwui/blob/main/docs/measurements.md#on-the-lowest-machine)
  before M6d.10b.
- **The music player's Android prototype** (M6d.0c): written in Compose and measured on the Pixel.
- **The system's dialog, the cursor held and the raw motion** (M6c.1b): on the owner's Linux
  desktop; the cursor and the motion also on X11 through XWayland.
- **Flying and orbiting in the zone** (M6c.2a): on the owner's Linux desktop and through XWayland.
- **Picking in the zone** (M6c.2b): on the owner's Linux desktop and X11 through XWayland; Alt and a click
  with a mouse of a fine resolution, which must not read it as an orbit.
- **Copy and paste in uwui's `application` example** (M6d.8a1, M6d.8a2): with the owner's own programs, on the Linux
  desktop, on Xwayland too (`env -u WAYLAND_DISPLAY`); on Windows 11, the text found by Win+V.
- **Two viewports and Blender's way** (M6c.2c): on Linux.
- **The handles** (M6c.3a): their feel, their hit areas and the snapping, in the yard and the zone.
- **Creating and arranging** (M6c.3b): creating, duplicating, copying between the yard and the
  zone, grouping and nudging, on Linux.
- **Placing prefabs and the history panel** (M6c.3c), with agents' names: in the yard and the zone, on Linux.
- **A level in several files** (M6c.6a2a): on a copy of the yard, *File > Make a file of the level…*, a lamp moved there, saved.
- **Play, and edits while playing** (M6c.4a, M6c.4b): Play, Pause, Step and Stop with *Hunna
  Wood* and the yard, on Linux.
- **Building the game again** (M6c.4c): a change of *Hunna Wood*'s rules built and started again,
  on Linux.
- **The hierarchy** (M6c.5a): on the zone; read by Orca on Linux.
- **Reparenting by drags** (M6c.5b): on the zone.
- **Hiding and locking** (M6c.5c): parts of the zone, on Linux.
- **The regions of tabs** (M6c.5d): resized and rearranged, on Linux.
- **Layouts kept, floating and closed panels** (M6c.5e): a layout kept across starts, a panel
  floated, moved and sized by its bar and its corner, closed and opened again where it was, on
  Linux.
- **macOS**, in the virtual machine (M6d.3c1): the editor's menus, shortcuts' sheet, `⇧⌘Z`, Apple's
  symbols; in a field, ⌘C, ⌘V, ⌘Z, Option with arrows, letters; `Alt+A`; Option alone.
  On a real Mac, `application`: resized without flash or stretch, 120 Hz, Retina; two GPUs,
  `UWUI_POWER_PREFERENCE=high` too; an external GPU unplugged, drawing, resting; wide-gamut colors.
- **Layouts migrated** (M6d.3c2): the editor's layout as kept before 0.7, on Linux, shown as it was at the first start of an editor of 0.7, then kept in
  `<program's name>.layout.kdl`; an editor before 0.7 started after it, which keeps its own.
- **Input methods as the host's outputs** (M6d.5c1): on the owner's Linux desktop with an input
  method of Japanese or Chinese: a composition in a field of the editor, its window beside the moving caret; the focus moved to
  another field and back, mid-composition: each kept as typed, the next starting clean. The same in uwui's `application` example (M6d.8b).
- **The clipboard through the outputs** (M6d.5c2): on the owner's Linux desktop, copy, cut and paste in a field of the editor, by the keys and between it and
  another program; the editor's own copy and paste of entities; on macOS, whether ⌘V asks the
  person before the engine reads, in a field and for the editor's paste.
- **A suspend counted** (M6d.5b): the editor on Linux, a
  notification shown, the machine suspended for a minute, the pointer moved as it wakes: the
  notification gone at that frame, and the log telling the time suspended.
- **Play by events** (M6d.9a1b2): `play.zone` on the owner's desktop, its time to control from the first
  `play/time` whose `held` is false.
- **A covered window at rest** (M6d.5c3b): *Hunna Wood* paused, its dev overlay open, the pointer
  leaving its window as another covers it, on macOS and on
  bare X11 (M6d.5e1): no frame asked while covered, drawn again once shown.
- **Each window's size and scale** (M6d.5e2): the editor moved between a Windows PC's displays of
  two scales: laid out at once, sharp.
- **An application on uwui's desktop host** (M6d.7a1 to M6d.7e2c2): `UWUI_TRACE=<file> cargo run
  -p uwui-desktop --example application -- --commands` on the owner's desktop: its window and bar,
  pointer on its buttons, list and dialog, rest; two windows, the bar:
  [M6d.7e1a](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7e1a--several-windows-on-linux)'s and
  [M6d.7e2a](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7e2a--uwuis-bar-under-weston-and-mutter)'s cards; closed by its button, then Ctrl+C; typing
  with the owner's layout: dead keys, Compose, a key held, the I-beam over its field; sharp on
  displays of two scales; its list scrolled fast, variable refresh on and off, smooth, few `missed` in its trace.
  On GNOME, [M6d.7e2b2](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7e2b2--wayland-gives-the-frame-its-margins)'s, in its card.
  On Xwayland (`env -u WAYLAND_DISPLAY`): pointer, wheel, rest; resized mid-scroll, `shown`
  lagging its frame as before; typing, layouts, cursors, `Xft.dpi` 144, touch.
  Suspended, deep then s2idle, at rest, Wayland, Xwayland: `resumed after <seconds> s`.
  On the owner's Windows devices, [M6d.7e2c2](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d7e2c2--windows-buttons-and-snap-layouts)'s.
- **A secret field heard** (M6d.9a3a1): the `interface` example's, by Orca: a password, nothing spelled.
- **Focus** (M6d.5e1): the editor on Linux, left by Alt and Tab, Alt held or mid-drag: no bar in
  focus, nothing dropped.
