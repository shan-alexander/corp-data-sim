---
tags: [adr, curriculum]
node_type: adr
aliases: [curriculum-directories]
---
# ADR-0015: Curriculum directories

## Status

Accepted (2026-11-28). The landing page and lesson URLs are [[docs/adr/0016-alpine-and-htmx]]. Lesson git state and the curriculum profile are [[docs/adr/0017-lesson-git-and-marts]].

## Context

[[docs/adr/0014-lesson-steps]] put every lesson in `curriculum/lessons/` and the finished Harborline project in `curriculum/harborline/`. That split names the company in one place and the lessons in another. A second curriculum would have to share `curriculum/lessons/` with Harborline, or invent a second convention.

The lesson files are still the student's memory. This decision is only about which directory those files live in.

## Decision

One curriculum is one directory under `curriculum/`. Its name is the company. Lessons and the finished project are children of that directory.

```text
curriculum/<name>/
  lessons/NN/     the student rbt project
  project/        the finished rbt project
```

Harborline is `curriculum/harborline/lessons/01`, `curriculum/harborline/lessons/02`, and `curriculum/harborline/project`. A new curriculum is a new directory with the same two children. It does not go in a shared `lessons/` folder.

`corp-data-sim ide` serves one curriculum. The default name is `harborline`, so the lessons directory is `curriculum/harborline/lessons/`. `--curriculum <name>` selects another. The name is one path segment of letters, digits, `_`, and `-`. Run shells `rbt run -p` at that lesson directory, relative to the repo.

`project run` defaults to `curriculum/harborline/project`.

From `curriculum/<name>/lessons/NN`, a root in `rbt_project.yml` climbs four directories to the repo. From `curriculum/<name>/project`, it climbs three. Harborline's lesson bronze root is `../../../../runs/harborline/raw`. The finished project's bronze root is `../../../runs/harborline/raw`. Output still lands in `runs/harborline/`.

## Alternatives considered

- Keep `curriculum/lessons/` and prefix lesson directories with the curriculum name. A second curriculum still shares one folder with Harborline, and the finished project stays a sibling that the name does not own.
- Leave the finished models at `curriculum/harborline/` beside `lessons/`. The answer key and the exercises would be one directory, and an agent looking for the project would also be looking at the starters.

## Consequences

- `curriculum/lessons/` is gone.
- Student SQL stays in `curriculum/<name>/lessons/NN`. The answer key stays in `curriculum/<name>/project`. Lesson starters do not receive a copy of that SQL.
- See [[docs/adr/0014-lesson-steps]], [[docs/adr/0013-developer-ide]], and [[docs/adr/0009-harborline-warehouse-layout]].

## Related

- [[docs/adr/0014-lesson-steps]]
- [[docs/adr/0013-developer-ide]]
- [[docs/adr/0009-harborline-warehouse-layout]]
- [[docs/goals/corporate-data-playground]]
- [[docs/plans/initial-architecture]]
