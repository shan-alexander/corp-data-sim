---
tags: [adr, ui, curriculum]
node_type: adr
aliases: [alpine-htmx]
---
# ADR-0016: Alpine.js and HTMX

## Status

Accepted (2026-11-28). The git terminal is [[docs/adr/0017-lesson-git-and-marts]].

## Context

[[docs/adr/0007-axum-server-rendered-html]] keeps every simulation UI in Rust: axum, HTML rendered on the server, no Node toolchain, and no WASM UI framework. [[docs/adr/0013-developer-ide]] is that UI for a lesson. The screen now needs a landing page, a curriculum index, file actions that behave like an editor, and errors that stay on the page.

A student clones the repo, runs the IDE, and opens port 8106. That first page is the front door. The lesson list and the workspace are the next two steps. Those three addresses have to be obvious in the browser.

The file tree, the delete confirmation, and the error toast are local page behavior. They do not change lesson progress. Progress is still the files in the lesson directory, scored by the Rust functions in [[docs/adr/0014-lesson-steps]].

## Decision

The IDE ships two small libraries and serves them itself: HTMX 2.0.4 and Alpine.js 3.14.9, from `crates/cds-ide/assets/`. There is no npm project, no bundler, and no second frontend crate.

Rust remains the model and the view. A Rust function still writes the HTML. HTMX is the controller for a form that changes a lesson: it posts the form and either redirects or raises an alert. Alpine owns only the chrome on the current page: the toast, the create popover, the rename field, and the delete confirmation. Hovering a file to reveal those icons is CSS.

The addresses are:

```text
GET /                                the landing page
GET /{curriculum}/                   the lesson list
GET /{curriculum}/lessons/NN         the workspace
POST /{curriculum}/lessons/NN/...    save, run, engage, files, tutorial, hint
```

`/` without a slash on a curriculum name redirects to the slashed list. One process can show every curriculum directory under `curriculum/` on the landing page. `corp-data-sim ide` still defaults to `harborline`, and `--curriculum NAME` still opens that curriculum. `--lesson N` redirects to `/{curriculum}/lessons/NN`.

A curriculum card is `curriculum/<name>/overview.md`. The title and summary are frontmatter. Each non-empty body line is one learning outcome. Harborline's card is the landing page a student sees first.

A mistake the student can fix (an empty name, a name already used, a locked step, a protected path) stays on the lesson. With HTMX the response is HTTP 200, `HX-Reswap: none`, and `HX-Trigger` carrying `cds-alert`. Without HTMX the response is a 303 back to the lesson with `alert=`. The page shows that text for 10 seconds, then fades it. The student can dismiss it. An unknown curriculum, lesson, or pebble stays 404.

`rbt_project.yml` can be edited and cannot be deleted or renamed, so the tree does not offer those two icons on it.

How to use the libraries in this crate is [[.grok/skills/alpine-htmx/SKILL.md]].

## Alternatives considered

- Leptos, Yew, or a React bundle. That is a second application and a Node or WASM toolchain, which [[docs/adr/0007-axum-server-rendered-html]] declined.
- Keep the file forms always visible and keep mistakes on a separate error page. The student leaves the lesson to read a sentence they could have seen in place.
- Store lesson progress in Alpine or in a database. The lesson files are already the memory.

## Consequences

- A new interactive control is HTML plus a small Alpine component, or a form with `hx-post`. It is not a new frontend project.
- Lesson progress, hints, and the pass gate stay in Rust.
- See [[docs/adr/0007-axum-server-rendered-html]], [[docs/adr/0013-developer-ide]], [[docs/adr/0014-lesson-steps]], and [[docs/adr/0015-curriculum-directories]].

## Related

- [[docs/adr/0007-axum-server-rendered-html]]
- [[docs/adr/0013-developer-ide]]
- [[docs/adr/0014-lesson-steps]]
- [[docs/adr/0015-curriculum-directories]]
- [[docs/goals/corporate-data-playground]]
- [[docs/plans/initial-architecture]]
