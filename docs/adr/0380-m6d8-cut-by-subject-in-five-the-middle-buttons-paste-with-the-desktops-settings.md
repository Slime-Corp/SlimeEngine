# 0380. M6d.8 cut by subject in five; the middle button's paste with the desktop's settings

- Status: Accepted; supersedes in part
  [0270](0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md)
  (how M6d.8 is cut)
- Date: 2026-12-25

## Context

M6d.8 gives uwui's desktop host the clipboard, input methods and screen readers. ADR-0270 cut it by
platform, as M6d.7. macOS's part waits for uwui's 1.0
([ADR-0353](0353-uwuis-1-0-for-the-owners-projects-linux-windows-and-android-phones-what-waits-what-is-withdrawn.md)).

The facts, read on 2026-12-25:

- The three subjects share little on one platform: Wayland's data device, its text input, and
  AccessKit's D-Bus have neither code nor test in common. One subject shares its contract with uwui
  across platforms.
- Input methods differ most: Wayland's `text-input-v3` tells states, Windows' Text Services
  Framework (TSF) asks questions in the middle of the host's own calls. A contract fixed on one
  alone would be rewritten for the other.
- On X11, an input method speaks XIM, an old protocol, or a D-Bus one for each method. Desktops on
  X11 today are Xfce, MATE, i3 and KDE's old session. Dead keys and Compose work there already.
- X11 and Wayland give a second clipboard, the *primary selection*: what is selected, pasted by the
  middle button. GNOME has a setting that turns it off, `gtk-enable-primary-paste`.

## Decision

The owner's decisions of 2026-12-25.

**M6d.8 is cut by subject,** each part in a session of its own, in this order:

- **M6d.8a1 — Copy and paste on Wayland and Windows,** with the contract of the layer
  ([ADR-0379](0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md)).
- **M6d.8a2 — Copy and paste on X11.**
- **M6d.8b — Input methods on Wayland,** opened by a throwaway trial on Wayland and on Windows, which
  fixes the contract for both.
- **M6d.8c — Input methods on Windows,** through TSF first. The `windows` crate, which wraps it,
  is a direct dependency to put to the owner then.
- **M6d.8d — Screen readers on Linux and Windows,** through AccessKit's adapter of each platform, new
  dependencies to put to the owner at its start.

**Input methods on X11 are left out**: a person who writes Chinese, Japanese or Korean in an X11
session composes nothing in an application on uwui's host.

**The middle button's paste comes with the desktop's settings,** at uwui's first stage, so that it
follows the person's choice from its first day. GNOME's order of a bar's buttons comes with them.

## Alternatives considered

- **By platform,** as ADR-0270 said: each session would learn three subjects and settle three
  contracts on one platform's word.
- **Copy and paste on every platform in one part:** X11's transfers in pieces and its hand-over to a
  manager are half a session by themselves.
- **The middle button's paste now, always on:** what most Linux programs do, but against the setting
  of a person who turned it off.
- **Never:** Linux users expect it, in a terminal most of all.

## Consequences

- Until M6d.8b and M6d.8c, an input method's text comes as a key's or not at all; until M6d.8d, no
  screen reader reads an application on uwui's desktop host.
- Images, files, rich text and drag and drop belong to none of the five parts.
- M6d.8's "Done when" is met at M6d.8d.

## Validation and reconsideration

Each part's card in [`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d8--the-desktop-host-clipboard-input-methods-accessibility)
says how it is checked. X11's input methods are reconsidered if a person asks for them.
