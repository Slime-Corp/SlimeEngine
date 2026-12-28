# 0355. A heavy component built by the program that asks it, on uwui's public contract

- Status: Accepted; supersedes in part [0190](0190-uwuis-requirements.md) (one crate of uwui's for each
  heavy component)
- Date: 2026-12-24

## Context

ADR-0190 gives uwui a crate for each heavy component: the editor of code, rich text, Markdown, the
terminal, PDF, the map, the web view, charts, conversations with AIs. Read on 2026-12-24, Pluto alone
asks all but charts and the map, and today draws its own in 43,366 lines, tests included. uwui takes
only needs that several kinds of applications have
([`uwui-needs.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/uwui-needs.md#how-to-read-it)).

## Decision

The owner's decision of 2026-12-24.

**A component that one program asks is built in that program's repository,** in a crate of its own, on
uwui's public API alone and under uwui's licences, so that it can move later. In Pluto: the terminal,
the view of code with its small edits, differences, Markdown, conversations with AIs, the composer with
its chips, web pages and PDF. **It joins uwui when a second program asks it,** or for the public launch,
the owner deciding each time.

**uwui builds the hard parts that they share:**

- one virtual list, its rows of any height, in one or two axes, keyed, its selection a model that
  reaches rows not built;
- text styled by ranges, with elements within its lines; a grid of glyphs drawn fast;
- popups anchored to a range of text;
- an image that comes from outside, which takes the pointer, the keyboard and an input method, and
  gives its own tree of meaning;
- one simple chart, which Pluto, Slatty and Opium ask.

**Pluto chooses its web engine and its reader of PDF itself,** by a trial. On Wayland a page can only
come as an image; the choice is between CEF, and WPE on Linux with WebView2 on Windows. PDFium is
recommended for PDF.

## Alternatives considered

- **Every component in uwui,** as written: ready for any program and for the launch, but some twenty
  milestones more before the 1.0, shaped by one program's needs.
- **Markdown and conversations in uwui, the rest outside:** the two most likely to be used again, but
  one program to try them.

## Consequences

- uwui's contract is proved from outside, by Pluto, before it is frozen.
- Pluto carries more code; a component copied into a second program instead of moved is a fault.
- The editor of code is not a component of uwui's: the screen "Zed's file" stays a bar for later.

## Validation and reconsideration

Read: the needs of eight programs and the engine; Pluto's lines counted. Estimated: the milestones.
Another decision is justified if a component needs a door that uwui's public API does not give and that
no other program would use.
