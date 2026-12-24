---
name: alpine-htmx
description: Use Alpine.js and HTMX in the Developer IDE. Read this when changing cds-ide pages, toasts, file actions, modals, or partial form posts.
---

# Alpine.js and HTMX

Rust writes the HTML. HTMX posts a lesson form and either redirects or raises an alert. Alpine runs the chrome on the current page: toasts, the create popover, the rename field, the delete confirmation, and whether the git terminal is open. Lesson progress stays in the lesson files. Page chrome is `docs/adr/0016-alpine-and-htmx.md`. The git terminal is `docs/adr/0017-lesson-git-and-marts.md`.

## Libraries

Vendored, no npm and no bundler:

- `crates/cds-ide/assets/htmx.min.js` is HTMX 2.0.4, served at `/assets/htmx.min.js`
- `crates/cds-ide/assets/alpine.min.js` is Alpine.js 3.14.9 (the CDN build, which starts itself), served at `/assets/alpine.min.js`

In the page shell, HTMX is a normal script in the head. `function cdsToasts()` is an inline script at the end of the body. Alpine is `defer` in the head, so it runs after `cdsToasts` exists. `[x-cloak] { display: none }` hides a control until Alpine starts.

The HTML is a Rust raw string. Do not put the two characters quote-hash in that string; it ends the literal. The editor script reads the textarea with `getElementById("ide")` for that reason.

## HTMX

- https://htmx.org/docs/
- https://htmx.org/docs/#ajax
- https://htmx.org/attributes/hx-post/
- https://htmx.org/headers/hx-redirect/
- https://htmx.org/headers/hx-trigger/
- https://htmx.org/docs/#requests

A form that changes a lesson sets `hx-post` to the same URL as `action`, and `hx-swap="none"`. Keep `method` and `action` so the form still works without the library.

When the request has `HX-Request`:

- Success is HTTP 200 and `HX-Redirect` to the lesson URL, including `file=` when a new file should open in the editor.
- A mistake the student can fix is HTTP 200, `HX-Reswap: none`, and `HX-Trigger` with `{"cds-alert":{"kind":"error","text":"..."}}`. That covers an empty name, a name already used, a locked step, and a protected path.

Without `HX-Request`, success and those mistakes are a 303 back to the lesson. A mistake adds `alert=` so the page can show the toast. Unknown curriculum, lesson, or pebble stays 404.

Run rbt returns the whole workspace, including the process output. That form does not use `hx-swap="none"`.

## Alpine

- https://alpinejs.dev/start-here
- https://alpinejs.dev/directives/data
- https://alpinejs.dev/directives/on
- https://alpinejs.dev/directives/show
- https://alpinejs.dev/directives/bind
- https://alpinejs.dev/globals/alpine-data
- https://alpinejs.dev/essentials/events

`x-data` on a file row holds `open` for the create popover and `renaming` for the rename field. `x-show` hides each one until the icon click. Each popover has a red `×` (`button.pop-x`) and closes on Escape. The delete dialog is one `role="dialog"` on the workspace. A row button dispatches `cds-confirm` with `path` and `label`. Escape or Cancel closes it. The confirm form posts `action=delete` and `confirm=delete`.

The toast region is `x-data="cdsToasts()"` and listens for `cds-alert` on the window. A full page load also prints the current message in the HTML, with `data-seed` and `data-kind`, so the text is present before Alpine runs. Alpine keeps it for 10 seconds, adds `toast-out` for the fade, then removes the node. The × button dismisses it immediately.

Hovering a row reveals `+`, `~`, and `×` with CSS. The titles are "New file or folder", "Rename", and "Delete". `+` on a folder creates inside it. `+` on a file creates a sibling. `+` on the Files label creates at the lesson root. `rbt_project.yml` has no rename and no delete.

Do not put tutorial state, the pass gate, or the open file in Alpine. `x-show` hides a node; it does not remove it. Buttons whose text is "New file", "New folder", "Rename", or "Delete" stay in the HTML.

## Git terminal

`POST /{curriculum}/lessons/NN/git` runs one simulated command. The form uses `hx-post`, `hx-target` of the log, and `hx-swap="beforeend"`. The log id is interpolated into the Rust string so the raw literal never contains quote-hash.

Alpine on the workspace root stores `git: false`, which is only whether the modal is open. The branch name, the score, and the hint are server HTML. The response appends log lines and sends out-of-band updates: `innerHTML` for `#branch-name` and `#git-hint`, `outerHTML` for `#score-chip`. Do not replace the branch button itself. Replacing it drops the Alpine click.

A command that changes the branch, a push, or the release sets `X-Cds-Refresh: 1`. Closing the modal reloads the lesson when the SQL textarea is unchanged. That redraws the step list and the commit button. Unsaved SQL stays put.

When that reload follows a branch change from `dev` to a feature branch, the page adds `branch-flash` to the branch button. The outline holds for about a second, then fades. `cdsBranchOpen` remembers the name from when the modal opened.

Without `HX-Request`, the same command is a 303 back to the lesson. The last line is `alert=`. The git record is still saved when the command changed it.

`hx-on::config-request="cdsStamp(event)"` adds the student's local `day` (`YYYY-MM-DD`) and `hour` (`0`–`23`) to the git post. The server skips the night bonus and the streak when those fields are missing.

## Reusable chrome

`pulse-breathe` is the neon outline that breathes. The header branch button gets it, with a Cuby pointer, when the next step is `pass: branch`. The class can sit on any element that should draw the eye.

`cdsGhost()` is the placeholder. The hint is the text of `.ghost-face` and the `data-hint` attribute. The input or textarea is transparent and sits above the face. Each typed character lowers the face opacity by `typed / hint.length`, down to 0. The git command, the new-file name, and the SQL editor all use `ghost_field` in Rust. Do not add a native `placeholder` beside it. After a git command, the form copies `#git-hint` into the face so the next command shows up.

The workspace shell fills the viewport. The lesson body scrolls in `.lesson-scroll`, and the editor textarea scrolls on its own. The lesson heading and the editor toolbar stay outside those scrollers. Save, Check YAML, and Run rbt sit in that toolbar. The Files panel is `flex: 1` under a pebbles panel sized to its content, so Files starts at the last pebble.

The tutorial button label is the current state: `Tutorial mode: on` or `Tutorial mode: off`. The posted value is the state it will become.

Show hint writes the chunk at the top of the file and leaves every other line where it is. A dirty editor is saved before that post, so text that has not been saved is part of the file the hint pushes down. If that same chunk is already at the top, it is not inserted again.

Ctrl+/ in the editor toggles a comment on the current lines. YAML uses `# `. SQL uses `-- `. Check YAML posts the textarea to `POST /{curriculum}/lessons/NN/yaml` and raises a toast. It does not write the file.

YAML and SQL are colored in place. The textarea keeps the real text, with `data-lang` of `yaml` or `sql`. A `<pre class="hl">` behind it paints the tokens, and the textarea text is transparent once that layer exists. The caret stays visible. Colors are mint keys, pink SQL keywords, amber strings, cyan numbers, orange booleans, lavender punctuation, and dusk-purple comments.

Every Snowflake link uses `target="_blank"`.

The landing page uses `cdsKonami()` on the gate. It posts `data-konami` through `htmx.ajax` and does not print the sequence. Keystrokes inside an input or textarea are ignored.

## Pages

`GET /` is the landing page. `GET /{curriculum}/` lists lessons. `GET /{curriculum}/lessons/NN` is the workspace. The landing card is `curriculum/<name>/overview.md`: `title` and `summary` in the frontmatter, one learning outcome on each body line.

## Adding a control

Prefer a server-rendered form with `hx-post`. Use Alpine when the interaction never needs a new lesson file: open a popover, confirm a delete, or show a toast. A new curriculum is a directory with `overview.md`, `lessons/`, and `project/`. It does not need a change to these libraries.
