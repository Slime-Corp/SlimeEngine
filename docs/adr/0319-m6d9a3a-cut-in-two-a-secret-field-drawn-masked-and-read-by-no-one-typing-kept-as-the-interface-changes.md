# 0319. M6d.9a3a cut in two; a secret field drawn masked and read by no one, typing kept as the interface changes

- Status: Accepted; decided by an agent in the owner's absence, on the owner's delegation of
  2026-12-12; approved by the owner on 2026-12-12;
  superseded in part by [0402](0402-an-element-kept-by-the-key-of-what-it-shows-a-persons-text-never-lost.md) (what a person types as the interface changes),
  [0403](0403-every-change-to-an-interface-carries-who-caused-it-what-an-agent-may-do.md) (what holds a secret, and how it is shown)
- Date: 2026-12-12

## Context

M6d.9a3a, "Attaching, and the person's consent"
([`stage-6d.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a3a2a--the-windowed-checks-in-yuna)), holds two works that
share no code: an agent attaching to a program already running as the person consents, and what
the person types kept from agents and from the interface's changes. The stage lets a milestone be
cut in two at its start.

The facts, read in the repository and in current documents on 2026-12-12 (the folders under
`.delegation/` are local; the documents are listed under *Sources*):

- A tool reaches a program only by starting it with a token in its environment; nothing finds a
  program already running, nothing asks the person, and a program on uwui alone listens to no one
  (`.delegation/m6d9a3a-attach-1/`). [ADR-0246](0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md)
  left the listening, the consent, its sign, the prompt an agent cannot answer and the program
  without a window to this milestone; [ADR-0269](0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md)
  the place of the tool's carrier.
- uwui has no secret text (`docs/debt.md`). A field's text leaves it through few places: its
  layout (`Ui::field_layout`), which drawing, captures, the screen readers' runs and the host's
  questions all read; `Meaning.value`, which AccessKit and every agent's summary read; the
  clipboard's one copy (`copy_from`); its undo's copies; and the engine's log of every platform
  event, which agents read through `read_logs`. Captures read the image drawn.
  (`.delegation/m6d9a3a-secrets-1/`).
- The field of the toolkits: a secret field draws a mask of the same length (GTK, Qt's
  `Password`, AppKit, WinUI, the web); Qt's and GTK's refuse copy and cut and keep no undo; the
  screen readers' APIs mark it (AccessKit's `Role::PasswordInput`, whose value holds only masking
  characters; AT-SPI, UI Automation, AppKit, Android); Linux has no capture-proof window, so only
  never drawing the characters keeps them from a capture
  (`.delegation/m6d9a3a-field-research-1/`).
- A field commits by Enter or as the focus leaves it
  ([ADR-0145](0145-text-edited.md)); one removed, or replaced under its key by another kind, frees
  what the person typed without committing it ([ADR-0294](0294-the-elements-contract-designed-by-e1-before-m6d10-on-a-prototype-thrown-away.md)
  records it). The editor's hierarchy keys its rows by number, as uwui's lists place them: an
  entity added above a row being renamed gives that row to another entity, and the rename ends,
  its text lost (`.delegation/m6d9a3a-typed-1/`).

## Decision

**M6d.9a3a is cut in two,** each part in a session of its own:

- **M6d.9a3a1 — Secrets, and what a person types.** A secret field; typing kept as the interface
  changes; the editor's rename kept on its entity.
- **M6d.9a3a2 — Attaching, and the person's consent.** A program that listens as the person allows,
  found by the tools; the consent agent by agent; the agent named in what it changes; a program on
  uwui alone attached in a headless Weston. Its questions are put at its start.

**A secret field** is a single-line field of text that the program makes secret,
`Element::secret_field`. uwui:

- draws it masked, one mask's character for each character the person typed, the caret and the
  selection placed on the mask; a capture shows the mask alone;
- gives screen readers its role, `PasswordInput`, its value as the mask and no runs of its text;
- gives agents its role and no value, and refuses an agent's setting of its value: an agent never
  reads nor writes a secret; a screen reader, the person's own, may set it;
- copies and cuts nothing from it, keeps no undo of it, and answers the host's questions about the
  text around its caret with nothing;
- gives the program its text, as every field does.

The engine's log of platform events writes no key's text and no input method's text, for any
field, since it cannot know which field holds the focus; uwui's screen readers' log writes no
value. A secret field's memory cleared after use, and an input method told of its purpose, stay
for later (`docs/debt.md`).

**What a person types is kept as the interface changes.** A field that holds what the person typed,
not yet committed, that the program removes or replaces under its key by another kind, gives the
program that text as committed, as a commit by a loss of focus does. The editor's hierarchy keeps a
rename on its entity: when its field goes because the rows moved, the text typed comes back in the
field of the entity's new row, with the focus, and the rename goes on until the person commits it.

## Alternatives considered

On the cut:

- **One milestone:** the card's whole; but a session that holds the attach's design, a carrier of
  uwui's own, the consent and the secrets together, at risk of stopping midway.

On the mask:

- **A mask of fixed length,** as Qt's `NoEcho`: hides the length too; but the caret and the
  selection then mean nothing to the person, and no toolkit does it by default.
- **Drawn as typed, hidden from readers alone:** no layout's change; but every capture, the agents'
  among them, shows the secret.

On an agent's writing:

- **Allowed, as for any field:** an agent could fill a password the person gave it; but then the
  agent holds the secret, against ADR-0246's rule, and a field cannot tell an agent's text from the
  person's.

On typing kept:

- **The editor's rows keyed by entity:** the rename's field kept as one element; but uwui's lists
  place their rows by number, the key that a long list's rows are read and recycled by.

## Consequences

- `uwui` gains `Element::secret_field` and a role; the interface family of agents names that role,
  a new version of the family with its kept copy
  ([ADR-0308](0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md)).
- A program learns, through `ActionKind::Committed`, the text of a field that no longer exists.
- The engine's log at TRACE no longer shows what keys type.
- M6d.9a3a2 starts from these, with its own design.

## Validation and reconsideration

Read: uwui's and the engine's code where a field's text goes, the editor's hierarchy, ADR-0246,
ADR-0294; current documents of AccessKit, AT-SPI, UI Automation, AppKit, Android, the web's
password field, Qt's and GTK's sources. A screen reader that cannot announce a password field
without its runs, or a person who needs to see the secret they type, would call for a field that
shows its text on demand, as WinUI's.

## Sources

Read on 2026-12-12.

- AccessKit: [`Role`](https://docs.rs/accesskit/latest/accesskit/enum.Role.html), its
  [common types](https://raw.githubusercontent.com/AccessKit/accesskit/main/common/src/lib.rs),
  and its adapters for
  [AT-SPI](https://raw.githubusercontent.com/AccessKit/accesskit/main/adapters/atspi-common/src/node.rs),
  [Windows](https://raw.githubusercontent.com/AccessKit/accesskit/main/adapters/windows/src/node.rs),
  [macOS](https://raw.githubusercontent.com/AccessKit/accesskit/main/adapters/macos/src/node.rs) and
  [Android](https://raw.githubusercontent.com/AccessKit/accesskit/main/adapters/android/src/node.rs).
- AT-SPI: [its roles](https://gnome.pages.gitlab.gnome.org/at-spi2-core/libatspi/enum.Role.html).
- UI Automation: [`IsPassword`](https://learn.microsoft.com/en-us/dotnet/api/system.windows.automation.automationelement.isPasswordProperty),
  [its properties](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-automation-element-propids),
  [its security](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-securityoverview).
- Windows: [WinUI's `PasswordBox`](https://learn.microsoft.com/en-us/windows/apps/design/controls/password-box),
  [`ES_PASSWORD`](https://learn.microsoft.com/en-us/windows/win32/controls/edit-control-styles),
  [`SetWindowDisplayAffinity`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity).
- AppKit: [`NSSecureTextField`](https://developer.apple.com/documentation/appkit/nssecuretextfield),
  [`kAXSecureTextFieldSubrole`](https://developer.apple.com/documentation/applicationservices/kaxsecuretextfieldsubrole),
  [`NSWindow.sharingType`](https://developer.apple.com/documentation/appkit/nswindow/sharingtype).
- Android: [`AccessibilityNodeInfo`](https://developer.android.com/reference/android/view/accessibility/AccessibilityNodeInfo),
  [`WindowManager.LayoutParams`](https://developer.android.com/reference/android/view/WindowManager.LayoutParams).
- The web: [the `password` input](https://html.spec.whatwg.org/multipage/input.html),
  [HTML-AAM](https://www.w3.org/TR/html-aam-1.0/).
- Qt: [`QLineEdit`](https://doc.qt.io/qt-6/qlineedit.html) and
  [its source](https://raw.githubusercontent.com/qt/qtbase/dev/src/widgets/widgets/qlineedit.cpp).
- GTK 4: [`GtkEntry:visibility`](https://docs.gtk.org/gtk4/property.Entry.visibility.html) and
  [`gtktext.c`](https://gitlab.gnome.org/GNOME/gtk/-/raw/main/gtk/gtktext.c).
- Wayland: [`ext-image-copy-capture-v1`](https://wayland.app/protocols/ext-image-copy-capture-v1);
  the portals' [`ScreenCast`](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.ScreenCast.html).
