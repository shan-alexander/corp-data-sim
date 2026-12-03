# Curriculum

One curriculum is `curriculum/<name>/`.

- `lessons/NN/` is the student rbt project. Pebbles are markdown files in `lessons/NN/pebbles/`. Steps are markdown files in `pebbles/<slug>/`.
- `project/` is the finished rbt project for that curriculum.
- A new curriculum is a new directory with those two children. Harborline is `curriculum/harborline/`.

The goal is [[docs/goals/corporate-data-playground]]. The directory decision is [[docs/adr/0015-curriculum-directories]]. Lesson steps and tutorial mode are [[docs/adr/0014-lesson-steps]]. The Developer IDE is [[docs/adr/0013-developer-ide]]. `overview.md` is the landing card: title, summary, and one outcome per line. See [[docs/adr/0016-alpine-and-htmx]].

Do not copy `project/` SQL into a lesson starter. Do not pre-materialize a lesson mart. The student's progress is the files in the lesson directory.

The first step of the first pebble can be `pass: branch`. Push publishes `hbl_lessonNN_dev_mart`. The prod release publishes `hbl_lessonNN_prod_mart`. See [[docs/adr/0017-lesson-git-and-marts]].
