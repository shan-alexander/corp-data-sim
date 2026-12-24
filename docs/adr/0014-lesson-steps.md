---
tags: [adr, ui, curriculum, axum]
node_type: adr
aliases: [lesson-steps]
---
# ADR-0014: Lesson steps

## Status

Accepted (2026-11-28). Where a curriculum's lessons and finished project live is [[docs/adr/0015-curriculum-directories]]. Lesson URLs and file alerts are [[docs/adr/0016-alpine-and-htmx]]. A branch step and the git record are [[docs/adr/0017-lesson-git-and-marts]]. Show hint inserts the next chunk at the top of the file, above text the student already typed. Ctrl+/ toggles a line comment in the editor. Check YAML reports whether a `.yaml` file parses, and does not save it.

## Context

[[docs/adr/0013-developer-ide]] made a lesson a rock and a pebble a chapter. A pebble passes when its model file has no `-- TODO:` line, and that pass opens the next pebble. That is enough for two lessons. It is not enough for the way an analyst actually works.

A project is a sequence of small files. Declare the sources. Stage some of them. Transform the staged rows into a mart. The Files menu has to be able to create a folder and a file, rename them, and delete them, because `sources/sources.yaml` is a file the student makes. The staging models that are already written stay in the tree. A later edit of lesson 1 can leave `stg_sfdc_contact.sql` and `stg_workday_worker.sql` in place and make `stg_sfdc_account.sql` and `stg_sfdc_user.sql` steps the student writes. The machine that gates those steps has to be the same machine lesson 2 already uses.

Harborline will not be the only curriculum. An agent adding a lesson needs a shape it can see in the repo: a rock, pebbles inside it, and steps inside a pebble. Each step has a name, a description, and a learning note that says why this chunk is the right size.

Tutorial mode is a layer on that sequence. Turned on, the current step is highlighted and a hint can drop the next chunk of a solution into the file as comments. Turned off, the sequence still gates. The highlight and the hint are the tutorial. The files are the progress.

## Decision

The curriculum is the program. The student's files are the memory. Rust evaluates a state machine over those files. DataFusion stays the warehouse for the simulated company and for the tables `rbt` builds. Progress is not a table in that warehouse, and it is not a SQLite database. A row that says a step passed would drift from the file the student is looking at. `lesson reset` would have to decide which memory survives. An agent would have to insert rows to add a lesson. The file is the fact. The function that reads it is the score.

### How a curriculum is laid out

One curriculum is a directory of lessons. Harborline's directory is `curriculum/lessons/`. A second curriculum is another directory passed to the IDE the same way. A rock is one numbered lesson. A pebble is one markdown file. A step is a markdown file in a folder whose name is the pebble's slug.

```text
curriculum/lessons/01/
  context.md
  pebbles/01-employee.md
  pebbles/01-employee/01-sources.md
  pebbles/01-employee/02-model.md
  models/
  sources/                  created by the student
  rbt_project.yml
  .cds/ui.json              tutorial preference, gitignored
```

Filename order is the sequence at every level. A pebble with no step folder keeps today's rule: its model file exists and no line starts with `-- TODO:`. A pebble with steps passes when every step passes. Lesson 2 has no step folder, so its gate is unchanged.

A step file:

```yaml
step: 1
name: Declare the sources
description: Name the ingest database the project reads.
learning_note: The declaration is the contract. Staging can change shape. The name stays.
creates: sources/sources.yaml
pass: contains
contains: hbl_analytics_prod_ingest
```

`pass` is one of `exists`, `directory`, `clear`, or `contains`. `exists` is a file or a folder. `directory` is a folder. `clear` is a file with no `-- TODO:` line. `contains` is a non-comment line that contains the needle. Comment lines, `#` and `--`, do not satisfy `contains`, so a hint cannot pass the step by itself.

`learning_note` is why the chunk is the right size. The UI shows it on the current step while tutorial mode is on.

Hint chunks are fences in the step file, opened with a `hint` info string. They are removed from anything the page renders. The order of the fences is the order of the chunks. A chunk body is the placeholder text, for example `version: 2` and `sources:` and `name: sfdc`.

### The state machine

`progress` walks the pebbles. `step_states` walks the steps of one pebble. Both are the same rule. The first unfinished item is Ready. Later items are Locked. An item that already satisfies its pass rule is Passed. There is no stored status.

A locked step refuses Start, Apply, save, and file creation for its `creates` path. The bronze, the staging files already in the project, and any path that is not a step stay writable. Deleting a file that a step required makes that step Ready again and locks what follows. The files that were already written stay on disk.

The progress root defaults to the lesson directory. `.cds/ui.json` keeps `root`. A relative path under the lesson is the user setting for where the work lives. `.` is the lesson directory. An absolute path, or a path that climbs out with `..`, is ignored and the lesson directory is used. Curriculum markdown stays in the lesson directory either way.

### Tutorial mode

`.cds/ui.json` stores `tutorial` as true or false. The default is false. The toggle posts to the IDE and rewrites that file.

Tutorial off: the lesson pane names the current step. The gate still holds.

Tutorial on: that step is drawn with a neon outline, in the lesson pane and on the file or the New file field it will create. Show hint inserts the next chunk as comment lines at the top of the file, between `cds-hint:` and `cds-hint-end:` markers, and pushes existing text down. The comments are a no-op. Hide hint removes the last chunk only when those lines are still the placeholder. A chunk the student has typed over stays. Show hint can be pressed once per chunk, so the student can take the first piece and write the rest.

### Files

The Files section lists the project: `rbt_project.yml`, folders, and `.sql`, `.yml`, `.yaml`, and `.md` files. `context.md`, `README.md`, `pebbles/`, and `.cds/` stay out of that tree. New folder, new file, rename, and delete post to `/lesson/NN/files`. Delete of a folder refuses a folder that still has children. Context, the pebble files, the README, and `rbt_project.yml` cannot be deleted or renamed. Saves reach the same set of files the tree can create, plus `rbt_project.yml`.

`sources/sources.yaml` is a lesson file. Lesson 1 asks for it before `dim_employee`. rbt still finds bronze from the staging model's own header. The YAML teaches the order: declare, stage, transform. It does not have to be wired into rbt for that lesson to be the right lesson.

## Alternatives considered

- SQLite for progress, tutorial flags, and hint chunks. The file would still be the thing the student edits, so the database would be a second copy. Reset, git, and an agent reading the repo would disagree with the copy.
- DataFusion tables for the same state. The warehouse is the simulated company and the marts a lesson builds. Putting the IDE's memory there ties tutorial mode to a catalog reload and to `lesson reset`.
- Gate only while tutorial mode is on. Turning the guide off would let a student open the last pebble first, and the sequence would be a skin.
- Score a step by running the Snowflake counts. Those counts depend on the full company. The step machine stays structural. The counts stay the check the student runs in Snowflake.

## Consequences

- `cds-ide` reads steps from `pebbles/<slug>/*.md` and computes Locked, Ready, and Passed from the progress root.
- Lesson 1's first pebble has two steps: declare `sources/sources.yaml`, then write `dim_employee`. Lesson 2 is unchanged until it grows a step folder.
- A later lesson 1 edit can delete `stg_sfdc_account.sql` and `stg_sfdc_user.sql` from the starter and add steps whose `creates` paths are those files. `stg_sfdc_contact.sql` and `stg_workday_worker.sql` stay the worked examples.
- See [[docs/adr/0013-developer-ide]], [[docs/adr/0006-datafusion-and-rbt]], and [[docs/adr/0007-axum-server-rendered-html]].

## Related

- [[docs/adr/0013-developer-ide]]
- [[docs/adr/0006-datafusion-and-rbt]]
- [[docs/adr/0007-axum-server-rendered-html]]
- [[docs/adr/0005-on-disk-run-directory]]
- [[docs/plans/initial-architecture]]
