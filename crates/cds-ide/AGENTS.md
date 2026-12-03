# cds-ide

`corp-data-sim ide` serves one curriculum from `curriculum/<name>/lessons/`. The default name is `harborline`. `--curriculum <name>` selects another. See [[docs/adr/0015-curriculum-directories]].

Progress is the lesson files. A Rust function over those files is the score. DataFusion stays the warehouse simulation. See [[docs/adr/0014-lesson-steps]].

The screen is one menu, the lesson in the middle, and SQL on the right. Snowflake stays its own UI. See [[docs/adr/0013-developer-ide]] and [[docs/goals/corporate-data-playground]].

`/` is the landing page. `/{curriculum}/` lists lessons. `/{curriculum}/lessons/NN` is the workspace. Alpine.js and HTMX are vendored for toasts, popovers, and form posts. See [[docs/adr/0016-alpine-and-htmx]] and `.grok/skills/alpine-htmx/SKILL.md`.

A pebble with no step folder passes when its model file has no `-- TODO:` line. A pebble with steps passes when every step passes. Tutorial mode adds the highlight and the hint. The gate stays on either way.

A lesson starts on branch `dev`. The header branch opens a git terminal. `pass: branch` is the feature-branch step. While that step is next, the branch button breathes and Cuby points at it. Push publishes `hbl_lessonNN_dev_mart`. The prod release publishes `hbl_lessonNN_prod_mart`. Git state is `.cds/git.json`. Points, trophies, the pebble streak, and the night bonus are `curriculum/<name>/.cds/profile.json`. See [[docs/adr/0017-lesson-git-and-marts]].
