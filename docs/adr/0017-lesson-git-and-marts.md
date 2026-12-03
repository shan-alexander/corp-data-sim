---
tags: [adr, ui, curriculum, warehouse]
node_type: adr
aliases: [lesson-git, lesson-marts]
---
# ADR-0017: Lesson git and marts

## Status

Accepted (2026-11-28)

## Context

[[docs/adr/0009-harborline-warehouse-layout]] reserved one database per lesson, `hbl_lesson_prod_mart_NN`, and left feature → develop → main for a later training UI. A lesson needs a dev mart the student can publish while they are still working, and a prod mart that stays still until they release. Those two databases have to be able to diverge.

[[docs/adr/0014-lesson-steps]] already scores a lesson from the files on disk. The branch, the commit ritual, and a score are not in those files. [[docs/adr/0016-alpine-and-htmx]] keeps Alpine on the current page. Closing the IDE has to leave the lesson where the student left it.

The company marts `hbl_analytics_dev_mart` and `hbl_analytics_prod_mart` stay reserved. This decision is the lesson-level rehearsal of that later flow.

## Decision

### Database names

Each lesson has two databases. `NN` is the lesson number, two digits.

| Database | When it changes |
| --- | --- |
| `hbl_lessonNN_dev_mart` | The student pushes a pebble. |
| `hbl_lessonNN_prod_mart` | The student finishes the prod release. |

`rbt` still writes the working build at `runs/harborline/lessons/NN/{stage,transform,mart}`. A push copies that Parquet into `lessons/NN/dev/{layer}` and registers `hbl_lessonNN_dev_mart`. The prod release copies the dev snapshot into `lessons/NN/prod/{layer}` and registers `hbl_lessonNN_prod_mart`. A later Run can change the working build and the next dev push. It does not change prod. `viz` and `report` stay empty.

Run does not publish. Snowflake still loads `catalog.json` once at startup, so the student restarts Snowflake after a push or a release. `lesson reset NN` removes both databases, the legacy name `hbl_lesson_prod_mart_NN`, and the lesson run directory. It also removes `curriculum/*/lessons/NN/.cds/git.json`. Points stay on the curriculum profile.

### Git terminal

This is a guided simulation. The lesson directory is not a git repository, and the IDE does not shell out to git.

The record is `progress_root/.cds/git.json`. The default progress root is the lesson directory. A GET does not create the file. A command that changes the record saves it. `git status` is such a command, so the first status creates the file.

A lesson starts on branch `dev`. The header shows that branch. Clicking it opens the terminal. The first step of the first pebble is `pass: branch`. The command is `git checkout -b feat/<name>`. The name is `feat/` plus letters, digits, hyphen, underscore, and dot. `..` is refused. The student can create that branch after editing files. The files stay. `pass: branch` stays passed once the feature name is stored, including while the prod release has them on `dev`.

One feature branch lasts the whole lesson. `git checkout <that-branch>` returns to it. `git checkout dev` waits until every pebble is passed and pushed.

When a pebble's steps pass, and it is the earliest passed pebble that is not pushed, Commit pebble opens the same terminal. The sequence is `git status`, `git add -U`, `git commit -m "any message"`, `git push`. The message may be double-quoted, single-quoted, or one bare word. A wrong order, an empty message, `git add` without `-U`, or an unknown command returns an error and the next command. `git push` publishes the dev mart. If the lesson has no Parquet yet, the push does not save, and the terminal says to run rbt.

When every pebble is pushed, Prod release opens the same terminal. The sequence is `git checkout dev`, `git merge <the feature branch>`, `git push`. That push publishes the prod mart from the dev snapshot.

Alpine stores only whether the terminal is open. HTMX posts the command, appends the lines, and updates the branch text, the score, and the hint in place. Closing the terminal reloads the lesson when the branch, a push, or the release changed and the SQL editor is unchanged, so the step list and the commit button catch up. Unsaved SQL stays on the page, and the step list catches up on the next navigation.

Show hint and Hide hint refuse a `pass: branch` step and point at the terminal.

### What is remembered

| File | Contents |
| --- | --- |
| Lesson files | Which steps pass. This stays the function in [[docs/adr/0014-lesson-steps]]. |
| `.cds/ui.json` | Tutorial on or off, and an optional relative root. |
| `.cds/git.json` | Branch, feature name, ritual, and commits. |
| `curriculum/<name>/.cds/profile.json` | Points, trophies, started lesson ids, the pebble streak, the last streak day, and the last night that paid. |

`curriculum/**/.cds/` and `curriculum/**/lessons/**/.cds/` are gitignored. There is no SQLite database and no DataFusion table for this state.

### The game

Points: 15 for the first feature branch, 25 for each push, 100 for a prod release, 5 for `git cuby`, 8 for `git blame cuby`, 15 for the landing-page sequence, 20 for the 33 `DELETED` identity rows, 10 for a late local night, 10 when a pebble streak reaches 2 days, 25 when it reaches 7 days, and 5 for each later day in that streak. Ranks are New hire (0–29), Analyst (30–119), Modeler (120–199), and Release captain (200+).

Trophies are `first-branch`, `first-push`, `shipped`, `cuby`, `blame-cuby`, `konami`, `deleted-rows`, `night-shift`, `streak`, and `week-streak`. Each trophy is awarded once on the curriculum profile. `first-branch`, `cuby`, `blame-cuby`, `konami`, and `deleted-rows` add points once. Every push adds 25. A later lesson's release adds 100 again. A new local night adds 10 again.

The git form sends the student's local day (`YYYY-MM-DD`) and hour (`0`–`23`). A missing or invalid stamp skips the night and the streak. Night is an hour at or after 22, or before 5. The night id is that calendar day from 22:00, and the previous calendar day before 05:00, so 01:00 stays on the night that started the evening before. The streak moves only when a pebble push publishes the dev mart on a new local day. The next calendar day increments it. Any other day sets it back to 1.

`git cuby` and `git blame cuby` are commands in the same terminal. The landing page listens for the arrow sequence and posts `/{curriculum}/konami`. The page does not print the sequence.

The `DELETED` trophy starts in Snowflake. A worksheet result whose SQL names `DELETED`, and which is either 33 rows containing that cell or one cell whose value is `33`, writes `meta/identity-erasure.found` under the run directory. A truncated grid does not count, and a table preview does not write the marker. The next lesson page in the Developer IDE grants the trophy and removes the marker. Snowflake does not depend on the IDE.

The mascot is Cuby, a cube with arms, legs, and ears. The stand-in is `crates/cds-ide/assets/cuby.svg`, served at `/assets/cuby.svg`. A later PNG library can drop in beside it:

- `crates/cds-ide/assets/cuby/idle.png`
- `crates/cds-ide/assets/cuby/hint.png`
- `crates/cds-ide/assets/cuby/cheer.png`
- `crates/cds-ide/assets/cuby/think.png`
- `crates/cds-ide/assets/cuby/wave.png`

When the next step is the feature branch, the header branch button uses the `pulse-breathe` outline and Cuby points at it. Placeholder text stays visible and fades as the field is typed. One helper covers the git command, the new-file name, and the SQL editor. The create and rename popovers close from a control on the popover. The Files panel starts under the last pebble. The lesson pane scrolls on its own, and its heading stays put. The tutorial button reads `Tutorial mode: on` or `Tutorial mode: off`.

## Alternatives considered

- A real git repository inside the lesson. The lesson tree is already inside the project repository.
- SQLite, or a DataFusion table, for progress. The lesson files are already the score. A second copy would drift.
- Publishing on every Run. Prod would move before the release.
- One lesson database. Dev and prod could not diverge.

## Consequences

- The student restarts Snowflake after a push or a release.
- A push that finds no Parquet can leave an empty lesson database in `catalog.json`. The git record stays unchanged.
- Company-level feature → develop → main remains open. See the backlog in [[docs/plans/initial-architecture]].
- See [[docs/adr/0009-harborline-warehouse-layout]], [[docs/adr/0013-developer-ide]], [[docs/adr/0014-lesson-steps]], [[docs/adr/0015-curriculum-directories]], and [[docs/adr/0016-alpine-and-htmx]].

## Related

- [[docs/adr/0009-harborline-warehouse-layout]]
- [[docs/adr/0013-developer-ide]]
- [[docs/adr/0014-lesson-steps]]
- [[docs/adr/0015-curriculum-directories]]
- [[docs/adr/0016-alpine-and-htmx]]
- [[docs/goals/corporate-data-playground]]
- [[docs/plans/initial-architecture]]
- [[docs/concepts/run-directory]]
