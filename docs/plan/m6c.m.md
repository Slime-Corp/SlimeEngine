# M6c.M — The merge tool of levels

After [M6c.6a3](m6c.6a3.md).

- **Goal.** Two people's or agents' edits of one level are merged by entity and component rather than by line.
- **Delivers.** A merge driver that Git runs, and its line in `.gitattributes`. It answers what text cannot: two entities added at one place, whose like lines Git
  keeps once ([ADR-0362](../adr/0362-levels-of-several-files.md)).
- **Done when.** Two edits of one part merged, those that conflict named by entity and component; CI is green.
- **Measured.** The quality bar's budget, *A level merged*, first set at Stage 10a.
