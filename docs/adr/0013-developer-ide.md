---
tags: [adr, ui, curriculum, axum]
node_type: adr
aliases: [developer-ide]
---
# ADR-0013: Developer IDE

## Status

Accepted (2026-11-26). Steps inside a pebble, tutorial mode, and file commands are [[docs/adr/0014-lesson-steps]]. Curriculum directories are [[docs/adr/0015-curriculum-directories]]. The landing page, lesson URLs, and local page behavior are [[docs/adr/0016-alpine-and-htmx]]. The lesson git terminal and the two lesson marts are [[docs/adr/0017-lesson-git-and-marts]]. The lesson pane and the editor pane each fill the workspace height and scroll on their own. Save, Check YAML, and Run rbt stay at the top of the editor pane. YAML and SQL in the editor use a retro palette: mint keys, pink keywords, amber strings, and cyan numbers. Lesson 3 is [[docs/adr/0018-subscriptions-arr-and-asc-606]].

## Context

Students currently meet Harborline in two places that have been doing each other's jobs. The lesson brief is a single README in `curriculum/lessons/NN`. The only browser is Snowflake on `127.0.0.1:8101`, which [[docs/adr/0009-harborline-warehouse-layout]] defined as a database tree, a SQL tab, and a results pane.

Lesson 1 asked for five models in one page. That is one rock. A working analyst finishes one model, checks the grain, and only then joins the next one. The brief needs to follow that rhythm. The place a student reads while they edit SQL is an editor, the shape of Zed or VS Code: a file tree, tabs, and a document that stays open.

[[docs/adr/0002-queryable-warehouse-and-facade-apps]] already gives every simulation its own localhost port. [[docs/adr/0007-axum-server-rendered-html]] keeps the UI in Rust: axum, HTML rendered on the server, no Node toolchain, no WASM framework. The editor chrome fits that rule. A language-server replica does not.

[[docs/adr/0009-harborline-warehouse-layout]] reserved the training UI and the feature → develop → main flow. This decision is the shell of that UI. The git flow stays later.

## Decision

The student's primary browser is the **Developer IDE** at `http://127.0.0.1:8106`. Snowflake stays the warehouse. The IDE holds the lesson. Snowflake holds databases, the SQL worksheet, and query results.

### Port and process

| Process | Port |
| --- | --- |
| Orchestrator | 8100 |
| Snowflake | 8101 |
| dbt | 8102 |
| NetSuite | 8103 |
| Workday | 8104 |
| Salesforce | 8105 |
| Developer IDE | 8106 |

The command is `corp-data-sim ide`, with `--lesson N`, `--port`, and `--run`. The default port is 8106. The home screen lists every directory under `curriculum/lessons/` that contains `context.md`. The crate is `cds-ide`. The orchestrator starts it. HTML is handwritten strings, the same approach as `cds-snowflake`.

The IDE links to `http://127.0.0.1:8101`. It does not open a worksheet, proxy SQL, or load `catalog.json`. Query results stay on the Snowflake page.

### What the screen is

The page has one menu, two panes, and a status bar.

- The menu is the left column. It lists the pebbles and the lesson files, `rbt_project.yml` and `models/`. One control collapses it to a thin sliver; the same control opens it again. The choice stays in the browser for the next page.
- To the right of the menu, the screen is split. The middle pane is the lesson: `context.md`, then the current pebble. The right pane is the SQL editor. Both stay on screen. Choosing a pebble keeps the open file. Choosing a file keeps the pebble.
- A separator between the panes can be dragged. Run sits under the editor. The status bar names the lesson and links to Snowflake.

The editor control is a textarea inside that chrome. Save posts the buffer back to the lesson file. A later pass may vendor one static editor script and still serve it from axum. That pass stays inside this decision. A Node or Vite app does not.

Markdown rendering, when the server exists, is a Rust CommonMark crate that leaves raw HTML in place, so a pebble can keep a collapsed `<details>` hint.

### How a lesson is laid out

One lesson is one rbt project. Pebbles are the narrative steps inside it. Models accumulate in `curriculum/lessons/NN/models`. Building pebble 2 leaves pebble 1's SQL on disk. Output still lands in `runs/harborline/lessons/NN`, and the catalog database is still `hbl_lesson_prod_mart_NN`.

```text
curriculum/lessons/01/
  context.md          middle pane, read-only in the IDE
  pebbles/            menu entries, read-only in the IDE
    01-employee.md
  models/             the file tree, editable
  rbt_project.yml     editable
  README.md           index for someone reading the repo
```

`context.md` frontmatter:

```yaml
kind: context
lesson: 1
title: People and accounts
```

Each pebble:

```yaml
pebble: 1
title: Employees
model: dim_employee
layer: mart
```

`layer` is `staging`, `transform`, or `mart`. The rail can mark a pebble present when `models/**/<model>.sql` exists. Filename order is the order students meet them. The `pebble` number matches that order.

A pebble also declares how the student engages:

```yaml
task: fill
opens: models/staging/stg_sfdc_product.sql
```

`task` is `write`, `fill`, or `read`. The file path is `models/staging/<model>.sql`, `models/transforms/<model>.sql`, or `models/marts/<model>.sql`, from `layer`. `creates:` overrides that path. `opens:` is another file the bar links, usually the staging extract the student should read.

Two fences are for the IDE. They are removed from the rendered prose:

- `sql skeleton` is the starter file.
- `sql helper <name>` is the SQL an Apply button inserts. The marker in the starter is a line whose text is `-- TODO: <name>`.

`POST /lesson/NN/engage` takes `pebble`, `action`, and, for apply, `helper`. The helper body is read from the pebble. The form cannot supply SQL.

`action=start` writes the skeleton when that file is absent, then opens it. When the file is already there, the IDE opens it and says "That file is already in the project." It does not overwrite. `action=apply` replaces the first matching `-- TODO:` line with the helper body. When the marker is already gone, the file stays as it is and the notice says "That TODO is already gone from the file." A repeated marker is filled one click at a time. When one remains, the notice says so. Apply is offered only after the file exists. If the editor has unsaved text, the page saves that text before start or apply.

A write pebble has a skeleton and no helper. The TODO lines are the student's. A fill pebble has one or more helpers. A read pebble opens a file and asks for no edit. A collapsed `<details><summary>Hint</summary>` may state the same SQL, so the student can type it.

Filename order is the sequence, for every lesson. The bronze and the files already in the project stay available. A pebble passes when its model file exists and no line starts with `-- TODO:`. The next pebble stays locked until then: its prose, its hints, Start, Apply, and a save of that model path are refused. Clearing the TODO lines opens the next pebble. Putting a TODO line back locks the later pebbles again and leaves their files on disk. The IDE does not score the Snowflake counts. Those stay the student's check. The same function serves lesson 1 and lesson 2.

Lesson 1 and lesson 2 both use this contract. A later lesson keeps its README as the brief until that lesson is split the same way.

The local workspace is the lesson directory in the repo. The IDE does not copy the lesson into the run directory. `lesson reset NN` still deletes built Parquet under `runs/harborline/lessons/NN` and empties that lesson database. Student SQL in `curriculum/lessons/NN` stays.

Writes are limited to `models/**/*.sql` and `rbt_project.yml` under the open lesson. The server rejects `..`, absolute paths, and any path outside that lesson. Context, pebbles, and `curriculum/harborline` (the finished project) are not save targets.

Run shells out to `rbt run -p curriculum/lessons/NN --format parquet` with the repo as the working directory and shows the process output in a panel under the editor. Run does not start Snowflake. A running Snowflake process still reloads `catalog.json` only when it is started again.

Lesson 1 is people and account history. Lesson 2 is products and opportunities: `dim_product`, `dim_date`, `tf_opportunity`, `fct_opportunity`, `fct_opportunity_line`, and `fct_opportunity_stage`. A later lesson keeps its README as the brief until that lesson is split the same way.

The simulated feature branch, `hbl_analytics_dev_mart`, and the merge to `main` stay reserved. They are not part of this screen.

## Alternatives considered

- Put the brief in a Snowflake tab. The warehouse screen would start teaching, and the editor would have nowhere to put the file the student is writing.
- One rbt project per pebble. The student would re-stage the same bronze five times, and later pebbles would lose the models they join.
- Copy `curriculum/lessons/NN` into the run directory and edit the copy. Two copies of the SQL drift, and reset would have to choose which one survives.
- A Vite or WASM editor as the first page. That breaks the server-rendered UI in [[docs/adr/0007-axum-server-rendered-html]] before the lesson text has a place to live.
- Teach feature → develop → main in the same slice as the editor shell. The git buttons need this screen first.

## Consequences

- `corp-data-sim ide` serves `cds-ide` at `http://127.0.0.1:8106`. Lesson 1 is `curriculum/lessons/01/context.md` and `curriculum/lessons/01/pebbles/`. Lesson 2 is `curriculum/lessons/02/` in the same shape.
- Snowflake's page stays a catalog tree, a SQL tab, and results. Restart it after `rbt run` or `lesson reset` to reload the catalog.
- A later lesson keeps its README as the brief until that lesson is split into pebbles. Start writes a skeleton once. Apply fills one `-- TODO:` line from the pebble and leaves student SQL alone when that line is gone.
- See [[docs/adr/0002-queryable-warehouse-and-facade-apps]], [[docs/adr/0007-axum-server-rendered-html]], and [[docs/adr/0009-harborline-warehouse-layout]].

## Related

- [[docs/adr/0002-queryable-warehouse-and-facade-apps]]
- [[docs/adr/0007-axum-server-rendered-html]]
- [[docs/adr/0009-harborline-warehouse-layout]]
- [[docs/adr/0011-accounts-keep-history]]
- [[docs/concepts/run-directory]]
- [[docs/plans/initial-architecture]]
