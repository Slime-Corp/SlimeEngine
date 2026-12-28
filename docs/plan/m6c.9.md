# M6c.9 — Windows check, documentation, release 0.7

After [M6c.Q5](m6c.q5.md), the last of Stage 6c.

- **Goal.** Stage 6c is done, checked on Windows, and released as 0.7.
- **Delivers.** The owner's check, on a Windows PC, of the programs that CI builds,
  with the checks that wait in [the list](../checks-by-hand.md) if the owner makes
  them then; the documents reread as a newcomer would read them; `CHANGELOG.md`'s section of 0.7;
  the release's checklist of [ADR-0177](../adr/0177-audits-and-releases.md), which
  [Releasing](../../CONTRIBUTING.md#releasing) gains: the update from 0.6 tested, the debug symbols
  kept, a run on each platform; the dependencies and `flake.lock` updated, each in a commit of its
  own; the release, as Releasing says; Stage 6c taken out of the roadmap.
- **Done when.** The owner ran `games/open-world`'s editor on Windows; the documents are reread and
  corrected; CI is green on the release commit; the tag and the GitHub release exist, with the
  Windows programs.
- **By hand.** On a hosted Windows machine: `games/open-world`'s editor, its dialogs, its
  viewport, Play, and the asset browser.
