# 0383. A level of several files saved whole, through a record beside it

- Status: Accepted
- Date: 2026-12-25

## Context

[ADR-0362](0362-levels-of-several-files.md) cuts a level into several files, its *parts*, so that
several people and agents change it at once. The editor refused such a level. To change one, it needs
an answer to what a single file never asked:

- No system changes several files at once. A crash between two renames leaves files of two saves: a
  lamp moved from one file to another is then in both, or in neither.
- A save that rewrites every file takes back what another person changed in one of them, and gives
  each branch changes that nobody made.
- Making a file, and moving an entity to it, is something that the person does, and wants to undo.

The owner took four decisions on 2026-12-25, one at a time: the record and its place, the file made
as a step, the milestone cut in two, and what opening some files alone will mean.

## Decision

**A file is a place in the level, and commands say it.** `Create`, `Place` and `Reparent` take the
`file` that holds an entity put under the level's root: a part's ID, or `.` for the level's own.
What is below an entity is in its file, always. A command that moves an entity to the root and names
no file leaves it in the file that holds it; one that creates names none for the level's own. The
root's children stay in the order of the files. So a step across files is an ordinary step: tried,
proposed by an agent, kept, undone and sent to the played game as any other.

**Making a file is a step.** `AddPart` adds a part to the level; the step touches no disk, and the next
save makes the file and its metadata file. Undone after a save, the next save withdraws the file:
it is set aside, `north.scene.withdrawn`, never deleted, and only if it holds exactly what the editor
wrote there. No step takes out a part that another step did not add.

**A save writes the files that changed, and no other.** Each file is compared with what the engine's
writer gave of it at the last save, or as the level opened, so that a file written by hand keeps its
form until something in it changes. A level of one file is written whenever it is asked, as before.

- A file to write that another program changed since stops the save, before anything is written.
- Another that changed is left as it is, and the save says so, once it checked that the level still
  reads with it. The check reads the level as opening it again would, from its own file on the disk:
  a merge that adds a part, moves one or takes one out stops no save of the other files, but for one
  that places a prefab not cooked yet ([`debt.md`](../debt.md)). A file to write that the level
  names no more, or names at another path, stops it, since its entities would be in no level.
- A file is looked at once more when its new text is on the disk beside it, just before the rename
  that replaces it. Another program's change made between that look and the rename is written over:
  no system offers the two as one operation.

**A record makes the save whole.** Every save forces the editor's journal to the disk first, so that
no file holds a step that a power cut took from the journal. A save of several files then:

1. writes a *record* beside the level, `zone.scene.writing`, whole or not at all: for each file,
   what it held and what it is to hold, each text a document of its own, since one for all would
   pass a document's limits;
2. writes each file, whole or not at all, if it still holds what it held; a scene file and its
   metadata file go together, the metadata first, or last when they are withdrawn, so that a cook
   meanwhile gives the scene no other ID;
3. removes the record.

Before the record is there, every file is as it was, and the save failed. Once it is there, the save
is made: a crash, a power cut or a refusal of the system only delays it. The next save, or the next
opening of the level, ends it first, once the opening holds the journal: the save may be another
editor's. It gives a file its new text only if the file still holds the old one; if it holds neither,
someone else wrote it, and the opening stops, says which, and changes nothing.

`--discard` then gives up the save, as it sets the journal aside with the steps not saved: each file
that the save wrote takes back what it held, and the one that someone else wrote stays. An entity
that moved between that one and another may then be in both, and the level does not open until a hand
takes it out of one; or in none. So the record is not removed but set aside,
`zone.scene.writing.discarded`, with what each file held before and after, and the editor says so.

A file that the system refuses is named, and waits. The cooker refuses a level with a record beside
it, since its files may not be of one save. A save of one file needs no record.

**The journal holds each file.** Version 3 of its format gives each file an entry of its own, since a
large level passes a document's limits in one; its mark of a save names each file's fingerprint
(BLAKE3). A crash after the last file and before the mark is known by them. Journals of versions 1
and 2 are read, and written again as version 3; a later one is refused and left as it is.

**A part alone is refused**, its level named. Changed alone, it may lose an entity that another file
names, and the level opens no more. The level is looked for in the program's sources, in the part's
directory and those inside it, and in the directories above; one elsewhere is not found.

**Later, in M6c.6a2b.** Opening some files alone will show the whole level: those not open are
locked, and never written. That half also brings the file that new entities go to, a part that opens
its level, and the conversion of an earlier layout proposed at opening.

## Alternatives considered

- **The record in the editor's journal**, as the milestone's card first said: the journal lies in the
  user's directories, on this machine. A level on a shared disk, or in a folder moved, would leave
  the cooker, the game and another editor without a word of a save cut half-way.
- **Going back when a file cannot be written:** the way back writes files too, and can be refused
  as well. Going forward needs one state fewer. It is kept for the person who asks it, when another
  program's change leaves no way forward.
- **Renames in a chosen order, without a record:** those that gain entities first. An entity is then
  never lost, but is in two files after a crash, and a file withdrawn has no order that is right.
- **A folder of the save replaced in one rename:** every file changes place, which Git, other editors
  and a watching cook take as a change of all; Windows refuses it while one file is open.
- **Making the file at once, on the disk:** an undo would then delete a file, and a crash would leave
  one that no level names.
- **Writing every file at each save:** simpler, and it defeats what the parts are for.

## Consequences

- Opening a level of several files writes it once in memory, to know the engine's text of each file.
  A save compares, and writes less ([`measurements.md`](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/measurements.md#m6c6a2a-a-level-of-several-files-saved-ryzen-7-7800x3d)).
- A record left beside a level must be neither committed nor removed by hand: it holds the end of a
  save. Opening the level in the editor ends it.
- A merge that changes a file while the editor holds steps not saved in that file stops the next
  save, as for a level of one file ([`debt.md`](../debt.md)).
- A program that writes a level's files without the editor must do as `slime_editor` does, or write
  one file at a time.
