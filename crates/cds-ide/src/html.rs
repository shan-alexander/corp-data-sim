use pulldown_cmark::{Options, Parser};

use crate::lesson::{Node, Step};

pub struct PebbleNav {
    pub slug: String,
    pub title: String,
    pub current: bool,
    pub present: bool,
    pub step: Step,
}

pub struct OpenBuffer {
    pub path: String,
    pub content: String,
}

pub struct GitChrome {
    pub branch: String,
    pub rank: String,
    pub points: u32,
    pub hint: String,
    pub release: bool,
    pub branch_next: bool,
    pub trophies: usize,
    pub streak: u32,
}

pub struct Page {
    pub curriculum: String,
    pub lesson_id: String,
    pub title: String,
    pub snowflake_url: String,
    pub prose_html: String,
    pub pebbles: Vec<PebbleNav>,
    pub tree: Vec<Node>,
    pub open: Option<OpenBuffer>,
    pub output: String,
    pub notice: String,
    pub notice_kind: String,
    pub run_label: String,
    pub engage_html: String,
    pub steps_html: String,
    pub tutorial: bool,
    pub highlight: Option<String>,
    pub prefill: Option<String>,
    pub git: GitChrome,
}

pub struct CurriculumCard {
    pub name: String,
    pub title: String,
    pub summary: String,
    pub outcomes: Vec<String>,
}

pub struct EngageView {
    pub task: String,
    pub slug: String,
    pub path: Option<String>,
    pub present: bool,
    pub has_skeleton: bool,
    pub opens: Option<String>,
    pub helpers: Vec<String>,
    pub step: Step,
    pub blocking_title: Option<String>,
    pub blocking_slug: Option<String>,
    pub model_locked: bool,
    pub commit: bool,
}

pub fn render_markdown(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    let parser = Parser::new_ext(markdown, options);
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, parser);
    html
}

pub fn landing(cards: &[CurriculumCard], snowflake_url: &str) -> String {
    let snow = escape(snowflake_url);
    let konami = cards
        .first()
        .map(|card| format!("/{}/konami", card.name))
        .unwrap_or_default();
    let body = if cards.is_empty() {
        format!(
            r#"<main class="gate"><header class="gate-bar"><span class="mark">Corp data sim</span><span>Developer IDE</span><a class="snow" href="{snow}" target="_blank" rel="noopener">Snowflake</a></header><p class="lede">No curriculum is in this repo yet.</p></main>{toasts}"#,
            snow = snow,
            toasts = toasts("", ""),
        )
    } else {
        let mut html = format!(
            r#"<main class="gate" x-data="cdsKonami()" data-konami="{konami}" @keydown.window="press($event)"><header class="gate-bar"><span class="mark">Corp data sim</span><span>Developer IDE</span><a class="snow" href="{snow}" target="_blank" rel="noopener">{snow}</a></header>"#,
            konami = escape(&konami),
            snow = snow,
        );
        for card in cards {
            html.push_str(&hero(card));
        }
        html.push_str("</main>");
        html.push_str(&toasts("", ""));
        html
    };
    document("Developer IDE", "landing", &body)
}

pub fn curriculum_index(
    card: &CurriculumCard,
    lessons: &[(String, String, String)],
    progress: &str,
    snowflake_url: &str,
) -> String {
    let items = if lessons.is_empty() {
        "<p class=\"lede\">No lesson with a context.md is in this curriculum yet.</p>".to_string()
    } else {
        let mut list = String::from(r#"<ol class="lesson-index">"#);
        for (id, title, status) in lessons {
            list.push_str(&format!(
                r#"<li><a href="/{name}/lessons/{id}"><span>{id}</span><strong>{title}</strong><em>{status}</em></a></li>"#,
                name = escape(&card.name),
                id = escape(id),
                title = escape(title),
                status = escape(status),
            ));
        }
        list.push_str("</ol>");
        list
    };
    document(
        &format!("{} lessons", card.title),
        "curriculum",
        &format!(
            r#"<header class="gate-bar"><a href="/">Corp data sim</a><span class="lesson-name">{title}</span><a class="snow" href="{snow}" target="_blank" rel="noopener">Snowflake</a></header>
<main class="index">
  <p class="eyebrow">Curriculum</p>
  <h1 class="index-title">{title}</h1>
  <p class="lede">{summary}</p>
  {progress}
  <h2>Lessons</h2>
  {items}
</main>"#,
            title = escape(&card.title),
            snow = escape(snowflake_url),
            summary = escape(&card.summary),
            progress = progress_line(progress),
            items = items,
        ),
    )
}

fn hero(card: &CurriculumCard) -> String {
    format!(
        r#"<article class="hero">
  <p class="eyebrow">Curriculum</p>
  <h1>{title}</h1>
  <p class="display">Build the warehouse the company actually runs.</p>
  <div class="lane" aria-hidden="true"></div>
  <p class="lede">{summary}</p>
  <a class="cta" href="/{name}/">Enter the {title} curriculum</a>
  {outcomes}
</article>"#,
        title = escape(&card.title),
        name = escape(&card.name),
        summary = escape(&card.summary),
        outcomes = outcome_list(&card.outcomes),
    )
}

fn progress_line(text: &str) -> String {
    if text.is_empty() {
        String::new()
    } else {
        format!(r#"<p class="rank-line">{}</p>"#, escape(text))
    }
}

fn git_bar(page: &Page) -> String {
    let neon = if page.git.branch_next {
        " step-next pulse-breathe"
    } else {
        ""
    };
    let coach = if page.git.branch_next {
        r#"<span class="coach"><span class="cuby-point" aria-hidden="true"><img src="/assets/cuby.svg" alt=""><i class="cuby-caret"></i></span>"#
    } else {
        ""
    };
    let coach_end = if page.git.branch_next { "</span>" } else { "" };
    let release = if page.git.release {
        r#"<button type="button" class="release" @click="openGit()">Prod release</button>"#
    } else {
        ""
    };
    format!(
        r#"{coach}<button type="button" id="branch-chip" class="branch-chip{neon}" title="Open the git terminal" @click="openGit()"><span id="branch-name">{branch}</span></button>{coach_end}<span id="score-chip" class="score-chip" title="{title}">{score}</span>{release}"#,
        coach = coach,
        neon = neon,
        branch = escape(&page.git.branch),
        coach_end = coach_end,
        title = escape(&score_title(page.git.streak, page.git.trophies)),
        score = escape(&score_text(
            page.git.points,
            &page.git.rank,
            page.git.streak
        )),
        release = release,
    )
}

fn score_text(points: u32, rank: &str, streak: u32) -> String {
    if streak >= 2 {
        format!("{points} · {rank} · {streak}-day streak")
    } else {
        format!("{points} · {rank}")
    }
}

fn score_title(streak: u32, trophies: usize) -> String {
    if streak >= 2 {
        format!("{streak}-day streak · {trophies} trophies")
    } else {
        format!("{trophies} trophies")
    }
}

fn git_modal(page: &Page, pebble: &str) -> String {
    let url = action_url(&page.curriculum, &page.lesson_id, "git");
    let target = "#git-log";
    format!(
        r#"<div class="modal-back git-back" x-show="git" x-cloak @click.self="git = false" role="dialog" aria-modal="true" aria-label="Git"><div class="git-window"><div class="git-side"><img class="cuby" src="/assets/cuby.svg" alt="Cuby"><p id="git-hint" class="git-hint">{hint}</p></div><div class="git-term"><div id="git-log" class="git-log" aria-live="polite"></div><form class="git-form" method="post" action="{url}" hx-post="{url}" hx-target="{target}" hx-swap="beforeend" hx-on::config-request="cdsStamp(event)" hx-on::after-request="this.reset(); var field = this.querySelector('input[name=command]'); var ghost = field && field.closest('.ghost-field'); var live = document.getElementById('git-hint'); if (ghost && live) {{ ghost.setAttribute('data-hint', live.textContent); var face = ghost.querySelector('.ghost-face'); if (face) face.textContent = live.textContent; }} if (field) field.dispatchEvent(new Event('input', {{ bubbles: true }})); if (event.detail.xhr && event.detail.xhr.getResponseHeader('X-Cds-Refresh') === '1') window.cdsGitRefresh = true"><input type="hidden" name="day" value=""><input type="hidden" name="hour" value="">{command}<input type="hidden" name="pebble" value="{pebble}"><button type="submit">Run</button></form></div></div></div>"#,
        hint = escape(&page.git.hint),
        url = escape(&url),
        target = target,
        command = ghost_field(
            "ghost-command",
            &page.git.hint,
            r#"<input name="command" autocomplete="off" spellcheck="false" aria-label="Git command" @input="sync()" x-init="sync()">"#,
        ),
        pebble = escape(pebble),
    )
}

fn ghost_field(class: &str, hint: &str, field: &str) -> String {
    format!(
        r#"<span class="ghost-field {class}" x-data="cdsGhost()" data-hint="{hint}"><span class="ghost-face" aria-hidden="true" :style="face()">{hint}</span>{field}</span>"#,
        class = class,
        hint = escape(hint),
        field = field,
    )
}

pub fn git_fragment(
    lines: &[(String, String)],
    branch: &str,
    points: u32,
    rank: &str,
    hint: &str,
    streak: u32,
    trophies: usize,
) -> String {
    let mut html = String::new();
    for (kind, text) in lines {
        html.push_str(&format!(
            r#"<div class="git-line {kind}">{text}</div>"#,
            kind = escape(kind),
            text = escape(text),
        ));
    }
    html.push_str(&format!(
        r#"<span id="branch-name" hx-swap-oob="innerHTML">{branch}</span><span id="score-chip" class="score-chip" hx-swap-oob="outerHTML" title="{title}">{score}</span><p id="git-hint" class="git-hint" hx-swap-oob="innerHTML">{hint}</p>"#,
        branch = escape(branch),
        title = escape(&score_title(streak, trophies)),
        score = escape(&score_text(points, rank, streak)),
        hint = escape(hint),
    ));
    html
}

fn outcome_list(items: &[String]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let mut html = String::from(r#"<ol class="outcomes">"#);
    for (index, item) in items.iter().enumerate() {
        html.push_str(&format!(
            "<li><span>{:02}</span><p>{}</p></li>",
            index + 1,
            escape(item),
        ));
    }
    html.push_str("</ol>");
    html
}

pub fn readme_only(curriculum: &str, lesson_id: &str, snowflake_url: &str) -> String {
    document(
        &format!("Lesson {lesson_id}"),
        "ide",
        &format!(
            r#"<header>
  <div class="mark">{curriculum}</div>
  <h1>Lesson {id}</h1>
  <a href="/{curriculum}/">Lessons</a>
  <a class="snow" href="{snow}" target="_blank" rel="noopener">Snowflake</a>
</header>
<main class="home">
  <p>Lesson {id} still uses its README as the brief. The lesson pane and the pebbles land when that lesson is split.</p>
</main>"#,
            curriculum = escape(curriculum),
            id = escape(lesson_id),
            snow = escape(snowflake_url),
        ),
    )
}

pub fn workspace(page: &Page) -> String {
    let slug = current_slug(page);
    let open_path = page.open.as_ref().map(|open| open.path.as_str());
    let close_href = lesson_href(&page.curriculum, &page.lesson_id, Some(&slug), None);
    let save_url = action_url(&page.curriculum, &page.lesson_id, "save");
    let editor = match &page.open {
        Some(open) => format!(
            r#"<form class="editor-form" {attrs}>
  <input type="hidden" name="path" value="{path}">
  <input type="hidden" name="pebble" value="{pebble}">
  <div class="editor-bar"><button type="submit">Save</button>{yaml}<button type="submit" form="rbt-run">Run rbt</button><span class="muted">Push publishes the dev mart. Restart Snowflake so the tree reloads.</span></div>
  {editor_field}
</form>"#,
            attrs = post_attrs(&save_url),
            path = escape(&open.path),
            pebble = escape(&slug),
            editor_field = ghost_field(
                "ghost-block",
                "Write the model, then Save. Run rbt builds it.",
                &format!(
                    r#"<textarea name="content" spellcheck="false" aria-label="{path}" data-comment="{comment}" data-lang="{lang}" @input="sync()" x-init="sync()">{content}</textarea>"#,
                    path = escape(&open.path),
                    comment = escape(editor_comment(&open.path)),
                    lang = escape(editor_lang(&open.path)),
                    content = escape(&open.content),
                ),
            ),
            yaml = yaml_button(&page.curriculum, &page.lesson_id, &open.path),
        ),
        None => r#"<div class="editor-bar"><button type="submit" form="rbt-run">Run rbt</button><span class="muted">Push publishes the dev mart. Restart Snowflake so the tree reloads.</span></div><p class="empty-ide">Open a SQL file from the menu.</p>"#.to_string(),
    };
    let file_label = match &page.open {
        Some(open) => format!(
            r#"<span class="file-name">{name}</span><a class="close" data-close="file" href="{back}" aria-label="Close">×</a>"#,
            name = escape(file_name(&open.path)),
            back = escape(&close_href),
        ),
        None => String::new(),
    };
    let output = if page.output.is_empty() {
        format!(
            "Run rbt to build this lesson. Push publishes hbl_lesson{}_dev_mart.",
            page.lesson_id
        )
    } else {
        page.output.clone()
    };
    let run_url = action_url(&page.curriculum, &page.lesson_id, "run");
    document(
        &format!("{} · Developer IDE", page.title),
        "ide",
        &format!(
            r#"<div class="shell" x-data="{{ git: false, openGit() {{ cdsBranchOpen(); this.git = true }} }}" x-effect="if (git) $nextTick(() => {{ var cmd = document.querySelector('input[name=command]'); if (cmd) cmd.focus() }}); if (!git) cdsBranchClose()" @keydown.escape.window="git = false">
<header>
  <div class="mark">{curriculum}</div>
  <h1>Developer IDE</h1>
  <span class="lesson-name">{title}</span>
  <a href="/{curriculum}/">Lessons</a>
  {gitbar}
  <a class="snow" href="{snow}" target="_blank" rel="noopener">Snowflake</a>
</header>
<div class="workspace" id="workspace">
  <input class="menu-toggle" type="checkbox" id="menu-toggle" aria-controls="menu">
  <aside id="menu" aria-label="Menu">
    <label class="collapse" id="collapse-menu" for="menu-toggle"><span class="when-open" aria-hidden="true">‹</span><span class="when-closed" aria-hidden="true">›</span><span class="collapse-label when-open">Hide menu</span><span class="collapse-label when-closed">Show menu</span></label>
    <div id="menu-body">
      <section class="panel pebbles-panel" aria-label="Pebbles">
        <div class="side-label">Pebbles</div>
        <ol class="pebbles">{pebbles}</ol>
      </section>
      <section class="panel files-panel" aria-label="Files">
        {files}
        {tree}
      </section>
    </div>
  </aside>
  <div class="panes" id="panes">
    <section id="lesson" data-pane="lesson" aria-label="Lesson">
      <div class="pane-head"><span>Lesson</span>{tutorial}</div>
      <div class="lesson-scroll">
      {engage}
      {steps}
      <article class="prose">{prose}</article>
      </div>
    </section>
    <div id="split" class="split" role="separator" aria-orientation="vertical" aria-label="Resize lesson and editor"></div>
    <section id="ide" data-pane="ide" aria-label="SQL">
      <div class="pane-head"><span>SQL</span>{file_label}</div>
      <div class="editor">{editor}</div>
      <form id="rbt-run" class="run" method="post" action="{run_url}">
        <input type="hidden" name="pebble" value="{pebble}">
        <input type="hidden" name="path" value="{path}">
      </form>
      <pre class="output" aria-label="rbt output">{output}</pre>
    </section>
  </div>
</div>
{modal}
{gitmodal}
{toasts}
<footer>
  <span>Lesson {id}</span>
  <span>{run_label}</span>
  <a href="{snow}" target="_blank" rel="noopener">Snowflake</a>
</footer>
</div>"#,
            curriculum = escape(&page.curriculum),
            title = escape(&page.title),
            snow = escape(&page.snowflake_url),
            pebbles = pebble_list(&page.curriculum, &page.lesson_id, &page.pebbles, open_path),
            files = files_header(page, &slug),
            tree = tree_html(page, &slug, open_path),
            prose = page.prose_html,
            engage = page.engage_html,
            steps = page.steps_html,
            tutorial = tutorial_toggle(
                &page.curriculum,
                &page.lesson_id,
                &slug,
                open_path,
                page.tutorial,
            ),
            file_label = file_label,
            editor = editor,
            run_url = escape(&run_url),
            id = escape(&page.lesson_id),
            pebble = escape(&slug),
            path = escape(open_path.unwrap_or("")),
            output = escape(&output),
            run_label = escape(&page.run_label),
            modal = confirm_modal(&page.curriculum, &page.lesson_id, &slug),
            gitbar = git_bar(page),
            gitmodal = git_modal(page, &slug),
            toasts = toasts(&page.notice, &page.notice_kind),
        ),
    )
}

pub fn locked_step(title: &str, file: &str) -> String {
    format!(
        r#"<h2>Locked</h2><p>Finish {title} before this step. {file} still has to pass. The bronze files stay in the tree.</p>"#,
        title = escape(title),
        file = escape(file),
    )
}

pub fn engage_bar(curriculum: &str, lesson_id: &str, view: &EngageView) -> String {
    if view.step == Step::Locked {
        let back = view
            .blocking_slug
            .as_deref()
            .map(|slug| lesson_href(curriculum, lesson_id, Some(slug), None))
            .unwrap_or_else(|| format!("/{curriculum}/lessons/{lesson_id}"));
        let title = view.blocking_title.as_deref().unwrap_or("the earlier step");
        return format!(
            r#"<div class="engage" data-task="{task}" data-step="locked"><span class="engage-kind">Locked</span><a class="engage-link" href="{href}">Back to {title}</a></div>"#,
            task = escape(&view.task),
            href = escape(&back),
            title = escape(title),
        );
    }
    let step = match view.step {
        Step::Passed => "passed",
        Step::Ready => "ready",
        Step::Locked => "locked",
    };
    let mut html = format!(
        r#"<div class="engage" data-task="{task}" data-step="{step}"><span class="engage-kind">{task}</span>"#,
        task = escape(&view.task),
        step = step,
    );
    if view.step == Step::Passed {
        html.push_str(r#"<span class="mark-passed">Passed</span>"#);
    }
    if let Some(path) = &view.opens {
        let href = lesson_href(curriculum, lesson_id, Some(&view.slug), Some(path));
        html.push_str(&format!(
            r#"<a class="engage-link" href="{href}">Open {name}</a>"#,
            href = escape(&href),
            name = escape(file_name(path)),
        ));
    }
    let engage_url = action_url(curriculum, lesson_id, "engage");
    if view.has_skeleton {
        if let Some(path) = &view.path {
            if view.present {
                let href = lesson_href(curriculum, lesson_id, Some(&view.slug), Some(path));
                html.push_str(&format!(
                    r#"<a class="engage-link" href="{href}">Open {name}</a>"#,
                    href = escape(&href),
                    name = escape(file_name(path)),
                ));
            } else if !view.model_locked {
                html.push_str(&format!(
                    r#"<form {attrs}><input type="hidden" name="pebble" value="{slug}"><input type="hidden" name="action" value="start"><button type="submit">Start {name}</button></form>"#,
                    attrs = post_attrs(&engage_url),
                    slug = escape(&view.slug),
                    name = escape(file_name(path)),
                ));
            }
        }
    }
    if view.commit {
        html.push_str(
            r#"<button type="button" class="commit" @click="openGit()">Commit pebble</button>"#,
        );
    }
    if view.present {
        for helper in &view.helpers {
            html.push_str(&format!(
                r#"<form {attrs}><input type="hidden" name="pebble" value="{slug}"><input type="hidden" name="action" value="apply"><input type="hidden" name="helper" value="{helper}"><button type="submit">Apply {helper}</button></form>"#,
                attrs = post_attrs(&engage_url),
                slug = escape(&view.slug),
                helper = escape(helper),
            ));
        }
    }
    html.push_str("</div>");
    html
}

pub fn fallback(message: &str) -> String {
    document(
        "Developer IDE",
        "ide",
        &format!(
            r#"<header><a href="/">Developer IDE</a></header><main class="home"><p class="error">{message}</p></main>"#,
            message = escape(message),
        ),
    )
}

fn current_slug(page: &Page) -> String {
    page.pebbles
        .iter()
        .find(|pebble| pebble.current)
        .map(|pebble| pebble.slug.clone())
        .unwrap_or_default()
}

fn pebble_list(
    curriculum: &str,
    lesson_id: &str,
    pebbles: &[PebbleNav],
    file: Option<&str>,
) -> String {
    let mut html = String::new();
    for pebble in pebbles {
        let step = match pebble.step {
            Step::Passed => "passed",
            Step::Ready => "ready",
            Step::Locked => "locked",
        };
        let class = if pebble.current {
            format!("{step} current")
        } else {
            step.to_string()
        };
        let mark = match pebble.step {
            Step::Passed => r#" <span class="mark-passed">passed</span>"#,
            Step::Ready if pebble.present => r#" <span class="mark-started">started</span>"#,
            _ => "",
        };
        html.push_str(&format!(
            r#"<li class="{class}"><a href="{href}">{title}</a>{mark}</li>"#,
            class = class,
            href = escape(&lesson_href(
                curriculum,
                lesson_id,
                Some(&pebble.slug),
                file
            )),
            title = escape(&pebble.title),
            mark = mark,
        ));
    }
    html
}

pub struct StepCard {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub learning_note: String,
    pub state: Step,
    pub hints: usize,
    pub shown: usize,
}

pub fn step_rail(
    curriculum: &str,
    lesson_id: &str,
    pebble: &str,
    cards: &[StepCard],
    tutorial: bool,
) -> String {
    if cards.is_empty() {
        return String::new();
    }
    let mut html = String::from(r#"<ol class="step-rail">"#);
    for card in cards {
        let state = match card.state {
            Step::Passed => "passed",
            Step::Ready => "ready",
            Step::Locked => "locked",
        };
        let neon = if tutorial && card.state == Step::Ready {
            " step-next"
        } else {
            ""
        };
        html.push_str(&format!(
            r#"<li class="step-card {state}{neon}" data-step-id="{slug}"><span class="engage-kind">{state}</span> <strong>{name}</strong>"#,
            state = state,
            neon = neon,
            slug = escape(&card.slug),
            name = escape(&card.name),
        ));
        if card.state != Step::Locked {
            html.push_str(&format!(
                "<p>{description}</p>",
                description = escape(&card.description)
            ));
        }
        if tutorial && card.state == Step::Ready {
            if !card.learning_note.is_empty() {
                html.push_str(&format!(
                    r#"<p class="learning-note">{note}</p>"#,
                    note = escape(&card.learning_note)
                ));
            }
            if card.hints > 0 && card.shown < card.hints {
                let label = if card.shown == 0 {
                    "Show hint"
                } else {
                    "Show next hint"
                };
                let hint_url = action_url(curriculum, lesson_id, "hint");
                html.push_str(&format!(
                    r#"<form {attrs}><input type="hidden" name="action" value="show"><input type="hidden" name="pebble" value="{pebble}"><input type="hidden" name="step" value="{slug}"><button type="submit">{label}</button></form>"#,
                    attrs = post_attrs(&hint_url),
                    pebble = escape(pebble),
                    slug = escape(&card.slug),
                    label = label,
                ));
            }
            if card.shown > 0 {
                let hint_url = action_url(curriculum, lesson_id, "hint");
                html.push_str(&format!(
                    r#"<form {attrs}><input type="hidden" name="action" value="hide"><input type="hidden" name="pebble" value="{pebble}"><input type="hidden" name="step" value="{slug}"><button type="submit">Hide hint</button></form>"#,
                    attrs = post_attrs(&hint_url),
                    pebble = escape(pebble),
                    slug = escape(&card.slug),
                ));
            }
        }
        html.push_str("</li>");
    }
    html.push_str("</ol>");
    html
}

fn tutorial_toggle(
    curriculum: &str,
    lesson_id: &str,
    pebble: &str,
    file: Option<&str>,
    tutorial: bool,
) -> String {
    let (value, label, class) = if tutorial {
        ("off", "Tutorial mode: on", "tutorial-toggle tutorial-on")
    } else {
        ("on", "Tutorial mode: off", "tutorial-toggle")
    };
    let file_input = match file.filter(|value| !value.is_empty()) {
        Some(file) => format!(
            r#"<input type="hidden" name="file" value="{file}">"#,
            file = escape(file)
        ),
        None => String::new(),
    };
    format!(
        r#"<form {attrs} class="{class}"><input type="hidden" name="tutorial" value="{value}"><input type="hidden" name="pebble" value="{pebble}">{file}<button type="submit">{label}</button></form>"#,
        attrs = post_attrs(&action_url(curriculum, lesson_id, "tutorial")),
        class = class,
        value = value,
        pebble = escape(pebble),
        file = file_input,
        label = label,
    )
}

enum NeonCreate {
    Off,
    Header,
    Dir(String),
}

fn neon_create(page: &Page) -> NeonCreate {
    if !page.tutorial {
        return NeonCreate::Off;
    }
    let Some(path) = page.prefill.as_deref() else {
        return NeonCreate::Off;
    };
    let parent = parent_of(path);
    if !parent.is_empty() && tree_has_dir(&page.tree, parent) {
        NeonCreate::Dir(parent.to_string())
    } else {
        NeonCreate::Header
    }
}

fn tree_has_dir(nodes: &[Node], dir: &str) -> bool {
    for node in nodes {
        if node.directory && node.rel.as_deref() == Some(dir) {
            return true;
        }
        if tree_has_dir(&node.children, dir) {
            return true;
        }
    }
    false
}

fn parent_of(path: &str) -> &str {
    match path.rfind('/') {
        Some(index) => &path[..index],
        None => "",
    }
}

fn files_header(page: &Page, pebble: &str) -> String {
    let neon = matches!(neon_create(page), NeonCreate::Header);
    let class = if neon {
        "icon-btn step-next"
    } else {
        "icon-btn"
    };
    let value = page.prefill.as_deref().unwrap_or("");
    format!(
        r#"<div class="files-head" x-data="{{ open: false }}"><div class="side-label">Files</div><button type="button" class="{class}" title="New file or folder" @click="open = !open">+</button>{form}</div>"#,
        class = class,
        form = create_form(&page.curriculum, &page.lesson_id, pebble, "", value,),
    )
}

fn tree_html(page: &Page, pebble: &str, open: Option<&str>) -> String {
    if page.tree.is_empty() {
        return "<p class=\"muted\">No SQL files yet.</p>".to_string();
    }
    let mut html = String::from("<ul class=\"tree\">");
    render_nodes(&mut html, page, pebble, &page.tree, open);
    html.push_str("</ul>");
    html
}

fn render_nodes(html: &mut String, page: &Page, pebble: &str, nodes: &[Node], open: Option<&str>) {
    let neon_dir = match neon_create(page) {
        NeonCreate::Dir(dir) => Some(dir),
        _ => None,
    };
    for node in nodes {
        let Some(rel) = node.rel.as_deref() else {
            continue;
        };
        let neon = node.directory && neon_dir.as_deref() == Some(rel);
        let prefill = if neon {
            page.prefill.as_deref().map(file_name).unwrap_or("")
        } else {
            ""
        };
        let create_dir = if node.directory { rel } else { parent_of(rel) };
        html.push_str(r#"<li><div class="tree-row" x-data="{ open: false, renaming: false }">"#);
        if node.directory {
            html.push_str(&format!(
                r#"<span class="dir" x-show="!renaming">{name}</span>"#,
                name = escape(&node.name),
            ));
        } else {
            let file_neon = if page.tutorial && page.highlight.as_deref() == Some(rel) {
                " step-next"
            } else {
                ""
            };
            let class = if open == Some(rel) {
                format!("current{file_neon}")
            } else {
                file_neon.trim().to_string()
            };
            html.push_str(&format!(
                r#"<a class="{class}" href="{href}" x-show="!renaming">{name}</a>"#,
                class = class,
                href = escape(&lesson_href(
                    &page.curriculum,
                    &page.lesson_id,
                    Some(pebble),
                    Some(rel),
                )),
                name = escape(&node.name),
            ));
        }
        if !protected_row(rel) {
            html.push_str(&rename_form(
                &page.curriculum,
                &page.lesson_id,
                pebble,
                rel,
                &node.name,
            ));
        }
        html.push_str(&row_actions(rel, &node.name, neon));
        html.push_str(&create_form(
            &page.curriculum,
            &page.lesson_id,
            pebble,
            create_dir,
            prefill,
        ));
        html.push_str("</div>");
        if !node.children.is_empty() {
            html.push_str("<ul>");
            render_nodes(html, page, pebble, &node.children, open);
            html.push_str("</ul>");
        }
        html.push_str("</li>");
    }
}

fn protected_row(rel: &str) -> bool {
    rel == "rbt_project.yml"
}

fn row_actions(rel: &str, name: &str, neon: bool) -> String {
    let class = if neon {
        "icon-btn step-next"
    } else {
        "icon-btn"
    };
    let mut html = format!(
        r#"<span class="row-actions"><button type="button" class="{class}" title="New file or folder" @click="open = !open">+</button>"#,
        class = class,
    );
    if !protected_row(rel) {
        html.push_str(
            r#"<button type="button" class="icon-btn" title="Rename" @click="renaming = !renaming">~</button>"#,
        );
        html.push_str(&format!(
            r#"<button type="button" class="icon-btn" title="Delete" @click="$dispatch('cds-confirm', {{ path: '{path}', label: '{label}' }})">×</button>"#,
            path = attr_js(rel),
            label = attr_js(name),
        ));
    }
    html.push_str("</span>");
    html
}

fn create_form(
    curriculum: &str,
    lesson_id: &str,
    pebble: &str,
    dir: &str,
    prefill: &str,
) -> String {
    format!(
        r#"<form class="create-pop" x-show="open" x-cloak @keydown.escape="open = false" {attrs}><button type="button" class="pop-x" title="Close" @click="open = false">×</button><input type="hidden" name="dir" value="{dir}"><input type="hidden" name="pebble" value="{pebble}">{name}<button type="submit" name="action" value="touch">New file</button><button type="submit" name="action" value="mkdir">New folder</button></form>"#,
        attrs = post_attrs(&action_url(curriculum, lesson_id, "files")),
        dir = escape(dir),
        pebble = escape(pebble),
        name = ghost_field(
            "ghost-line",
            "name.sql",
            &format!(
                r#"<input name="name" value="{prefill}" aria-label="Name" @input="sync()" x-init="sync()">"#,
                prefill = escape(prefill),
            ),
        ),
    )
}

fn rename_form(curriculum: &str, lesson_id: &str, pebble: &str, rel: &str, name: &str) -> String {
    format!(
        r#"<form class="rename-pop" x-show="renaming" x-cloak @keydown.escape="renaming = false" {attrs}><button type="button" class="pop-x" title="Close" @click="renaming = false">×</button><input type="hidden" name="action" value="rename"><input type="hidden" name="path" value="{path}"><input type="hidden" name="pebble" value="{pebble}"><input name="name" value="{name}" aria-label="Rename {path}"><button type="submit">Rename</button></form>"#,
        attrs = post_attrs(&action_url(curriculum, lesson_id, "files")),
        path = escape(rel),
        pebble = escape(pebble),
        name = escape(name),
    )
}

fn confirm_modal(curriculum: &str, lesson_id: &str, pebble: &str) -> String {
    format!(
        r#"<div class="modal-back" x-data="{{ open: false, path: '', label: '' }}" x-show="open" x-cloak @cds-confirm.window="open = true; path = $event.detail.path; label = $event.detail.label" @keydown.escape.window="open = false" @click.self="open = false" role="dialog" aria-modal="true" aria-label="Delete"><form class="modal" {attrs}><h2>Delete</h2><p>Delete <strong x-text="label"></strong>?</p><p>Are you sure?</p><input type="hidden" name="action" value="delete"><input type="hidden" name="confirm" value="delete"><input type="hidden" name="pebble" value="{pebble}"><input type="hidden" name="path" :value="path"><div class="modal-actions"><button type="button" @click="open = false">Cancel</button><button type="submit">Delete</button></div></form></div>"#,
        attrs = post_attrs(&action_url(curriculum, lesson_id, "files")),
        pebble = escape(pebble),
    )
}

fn toasts(text: &str, kind: &str) -> String {
    let shell = r#"<div id="toasts" class="toasts" x-data="cdsToasts()" x-init="seed()" @cds-alert.window="push($event.detail)">"#;
    if text.is_empty() {
        return format!("{shell}</div>");
    }
    let role = if kind == "error" { "alert" } else { "status" };
    format!(
        r#"{shell}<div class="toast {kind}" role="{role}" data-live><span>{text}</span><button type="button" class="icon-btn" title="Dismiss" @click="dismiss($el.parentNode)">×</button></div></div>"#,
        kind = escape(kind),
        role = role,
        text = escape(text),
    )
}

fn post_attrs(url: &str) -> String {
    format!(
        r#"method="post" action="{url}" hx-post="{url}" hx-swap="none""#,
        url = escape(url),
    )
}

fn action_url(curriculum: &str, lesson_id: &str, verb: &str) -> String {
    format!("/{curriculum}/lessons/{lesson_id}/{verb}")
}

fn lesson_href(
    curriculum: &str,
    lesson_id: &str,
    pebble: Option<&str>,
    file: Option<&str>,
) -> String {
    let mut href = format!("/{curriculum}/lessons/{lesson_id}");
    let mut parts = Vec::new();
    if let Some(pebble) = pebble.filter(|value| !value.is_empty()) {
        parts.push(format!("pebble={}", query_encode(pebble)));
    }
    if let Some(file) = file.filter(|value| !value.is_empty()) {
        parts.push(format!("file={}", query_encode(file)));
    }
    if !parts.is_empty() {
        href.push('?');
        href.push_str(&parts.join("&"));
    }
    href
}

fn attr_js(value: &str) -> String {
    escape(&value.replace('\\', "\\\\").replace('\'', "\\'"))
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn editor_comment(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "yaml" | "yml" => "# ",
        "sql" => "-- ",
        _ => "",
    }
}

fn editor_lang(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "yaml" | "yml" => "yaml",
        "sql" => "sql",
        _ => "",
    }
}

fn yaml_button(curriculum: &str, lesson_id: &str, path: &str) -> String {
    let lower = path.rsplit('.').next().unwrap_or("");
    if lower != "yaml" && lower != "yml" {
        return String::new();
    }
    let url = action_url(curriculum, lesson_id, "yaml");
    format!(
        r#"<button type="button" class="yaml-check" hx-post="{url}" hx-swap="none" hx-include="closest form">Check YAML</button>"#,
        url = escape(&url),
    )
}

fn document(title: &str, class: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{title}</title>
  <script src="/assets/htmx.min.js"></script>
  <script defer src="/assets/alpine.min.js"></script>
  <style>
    {css}
  </style>
</head>
<body class="{class}">
{body}
<script>
{toasts}
{script}
</script>
</body>
</html>"#,
        title = escape(title),
        class = escape(class),
        css = CSS,
        body = body,
        toasts = TOASTS,
        script = SCRIPT,
    )
}

pub fn query_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const CSS: &str = r#"
:root { color-scheme: dark; }
* { box-sizing: border-box; }
html, body { margin: 0; height: 100%; }
body {
  display: flex;
  flex-direction: column;
  background: #1e1e1e;
  color: #d4d4d4;
  font: 14px/1.45 "Segoe UI", sans-serif;
}
header, footer {
  display: flex;
  align-items: center;
  flex: none;
  gap: 16px;
  min-height: 40px;
  padding: 0 14px;
  background: #181818;
  border-bottom: 1px solid #111;
}
header { position: relative; z-index: 20; }
.workspace { position: relative; z-index: 1; }
footer { border-bottom: 0; border-top: 1px solid #111; color: #9aa0a6; }
h1 { margin: 0; font-size: 14px; font-weight: 600; }
.mark { color: #6cb6ff; font-size: 12px; letter-spacing: 0.04em; text-transform: uppercase; }
a { color: #6cb6ff; text-decoration: none; }
a:hover { text-decoration: underline; }
.snow { margin-left: auto; }
body:has(.shell) { overflow: hidden; }
.shell { flex: 1; min-height: 0; display: flex; flex-direction: column; overflow: hidden; }
.workspace { flex: 1; display: flex; min-height: 0; overflow: hidden; }
.menu-toggle { position: absolute; opacity: 0; pointer-events: none; }
#menu {
  width: 260px;
  display: flex;
  flex-direction: column;
  flex: none;
  background: #252526;
  border-right: 1px solid #111;
  min-height: 0;
  overflow: hidden;
}
#menu-body { overflow: auto; flex: 1; padding-bottom: 24px; }
.menu-toggle:checked + #menu { width: 40px; }
.menu-toggle:checked + #menu #menu-body { display: none; }
.collapse {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 36px;
  padding: 0 10px;
  color: #d4d4d4;
  cursor: pointer;
  user-select: none;
}
.collapse:hover { background: #2a2d2e; }
.menu-toggle:checked + #menu .collapse {
  flex-direction: column;
  justify-content: flex-start;
  padding-top: 10px;
  min-height: 100%;
}
.when-closed { display: none; }
.menu-toggle:checked + #menu .when-open { display: none; }
.menu-toggle:checked + #menu .when-closed { display: inline; }
.collapse-label { font-size: 12px; }
.menu-toggle:checked + #menu .collapse-label {
  writing-mode: vertical-rl;
  transform: rotate(180deg);
  letter-spacing: 0.08em;
}
.side-label {
  padding: 10px 14px 4px;
  color: #9aa0a6;
  font-size: 11px;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}
.pebbles, .tree, .lessons { list-style: none; margin: 0; padding: 0 0 0 14px; }
.pebbles li, .tree li { margin: 2px 0; }
.pebbles a, .tree a { color: #d4d4d4; }
.pebbles .current > a { color: white; font-weight: 600; }
.mark-present, .mark-passed { color: #89d185; font-size: 11px; }
.mark-started { color: #cca700; font-size: 11px; }
.pebbles .locked > a { color: #8a8a8a; }
.file-create, .file-ops form, .step-card form, .tutorial-toggle { display: flex; gap: 4px; margin: 0; }
.file-create { padding: 4px 14px; }
.file-create input, .file-ops input {
  width: 100%;
  min-width: 0;
  background: #1e1e1e;
  color: #d4d4d4;
  border: 1px solid #3c3c3c;
}
.file-ops { margin: 2px 0 6px; }
.file-ops summary { cursor: pointer; color: #9aa0a6; font-size: 11px; }
.step-rail { list-style: none; margin: 0; padding: 8px 12px; }
.step-card { margin: 0 0 8px; padding: 8px 10px; background: #252526; border: 1px solid #333; }
.step-card.locked { color: #8a8a8a; }
.learning-note { color: #d7c4ff; }
.step-next { box-shadow: 0 0 0 1px #5ef2c4, 0 0 14px #39f3c3; }
@keyframes cds-breathe {
  0%, 100% { box-shadow: 0 0 0 1px #5ef2c4, 0 0 8px rgba(57, 243, 195, 0.45); }
  50% { box-shadow: 0 0 0 2px #b8ffe9, 0 0 22px rgba(57, 243, 195, 0.95); }
}
.pulse-breathe { animation: cds-breathe 1.8s ease-in-out infinite; }
@keyframes cds-branch-fade {
  0%, 55% { box-shadow: 0 0 0 2px #b8ffe9, 0 0 18px rgba(57, 243, 195, 0.9); }
  100% { box-shadow: 0 0 0 0 rgba(57, 243, 195, 0); }
}
.branch-flash { animation: cds-branch-fade 1.7s ease-out 1 forwards; }
.coach { position: relative; display: inline-flex; }
.cuby-point {
  position: absolute;
  z-index: 25;
  top: calc(100% + 6px);
  left: 4px;
  width: 72px;
  pointer-events: none;
}
.cuby-point img { width: 72px; height: auto; display: block; filter: drop-shadow(0 10px 16px rgba(0, 0, 0, 0.45)); }
.cuby-caret {
  position: absolute;
  top: -8px;
  left: 28px;
  border-left: 7px solid transparent;
  border-right: 7px solid transparent;
  border-bottom: 8px solid #5ef2c4;
}
.tutorial-on button { box-shadow: 0 0 10px #39f3c3; }
.pane-head form { margin: 0; }
.dir { color: #9aa0a6; }
.tree a.current { color: white; font-weight: 600; }
.tree ul { list-style: none; padding-left: 14px; }
.panes {
  flex: 1;
  display: grid;
  grid-template-columns: minmax(280px, 1fr) 6px minmax(320px, 1fr);
  grid-template-rows: minmax(0, 1fr);
  min-width: 0;
  min-height: 0;
  height: 100%;
  overflow: hidden;
}
.split { cursor: col-resize; background: #111; }
.split:hover, .split:focus { background: #0e639c; }
.pane-head, #lesson, #ide { min-width: 0; min-height: 0; }
#lesson, #ide {
  display: flex;
  flex-direction: column;
  height: 100%;
  overflow: hidden;
  background: #1e1e1e;
}
.engage {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  background: #252526;
  border-bottom: 1px solid #111;
}
.engage-kind {
  color: #6cb6ff;
  font-size: 11px;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}
.engage form { margin: 0; }
.engage-notice {
  margin: 0;
  padding: 6px 12px;
  color: #d4d4d4;
  background: #252526;
  border-bottom: 1px solid #111;
}
.engage-link {
  color: #d4d4d4;
  border: 1px solid #3c3c3c;
  padding: 5px 10px;
}
.pane-head {
  display: flex;
  align-items: center;
  flex: none;
  gap: 10px;
  min-height: 35px;
  padding: 0 12px;
  background: #2d2d2d;
  border-bottom: 1px solid #111;
  color: #bbbbbb;
}
.file-name { color: white; }
.close { margin-left: auto; color: #bbbbbb; padding: 0 6px; }
.editor { flex: 1; min-height: 0; display: flex; flex-direction: column; overflow: hidden; }
.empty-ide { margin: 24px; color: #9aa0a6; }
.lesson-scroll { flex: 1; min-height: 0; overflow: auto; }
.prose { padding: 22px 28px 48px; overflow: visible; }
.prose h1 { font-size: 28px; font-weight: 600; margin: 0 0 12px; }
.prose h2 { font-size: 18px; margin: 28px 0 8px; }
.prose p, .prose li { color: #cccccc; }
.prose code, .prose pre { font-family: Consolas, ui-monospace, monospace; }
.prose pre, .prose code { background: #2a2a2a; }
.prose pre { padding: 12px; overflow: auto; }
.prose code { padding: 0 4px; }
.prose details { margin: 16px 0; border: 1px solid #333; padding: 8px 12px; background: #252526; }
.editor-form { flex: 1; min-height: 0; display: flex; flex-direction: column; overflow: hidden; }
textarea {
  flex: 1;
  width: 100%;
  min-height: 0;
  height: 100%;
  resize: none;
  overflow: auto;
  border: 0;
  padding: 16px 18px;
  background: #1e1e1e;
  color: #d4d4d4;
  font: 14px/1.5 Consolas, ui-monospace, monospace;
  white-space: pre-wrap;
  overflow-wrap: break-word;
  tab-size: 2;
}
.editor-bar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  flex: none;
  gap: 12px;
  padding: 8px 12px;
  background: #252526;
  border-bottom: 1px solid #111;
}
.editor-bar .muted { flex: 1 1 180px; }
form.run { margin: 0; height: 0; overflow: hidden; }
button {
  background: #0e639c;
  color: white;
  border: 0;
  padding: 6px 12px;
  font: inherit;
  cursor: pointer;
}
button:hover { background: #1177bb; }
.output {
  flex: 0 1 180px;
  min-height: 88px;
  max-height: 28%;
  margin: 0;
  overflow: auto;
  padding: 10px 12px;
  background: #111;
  color: #d4d4d4;
  font: 12px/1.45 Consolas, ui-monospace, monospace;
  white-space: pre-wrap;
}
.home { padding: 28px; max-width: 720px; }
.home .lessons { padding-left: 18px; list-style: decimal; }
.muted { color: #9aa0a6; }
.error { border-left: 4px solid #f14c4c; padding-left: 12px; }
[x-cloak] { display: none !important; }
#menu-body { display: flex; flex-direction: column; overflow: auto; padding-bottom: 0; }
.pebbles-panel {
  flex: 0 0 auto;
  overflow: visible;
  background: #252526;
  border-bottom: 1px solid #3c3c3c;
}
.files-panel {
  flex: 1 1 auto;
  min-height: 0;
  overflow: auto;
  background: #1e1e1e;
}
.files-head {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  align-items: center;
  background: #1e1e1e;
}
.files-head .side-label { flex: 1; }
.tree-row { position: relative; display: flex; align-items: center; gap: 4px; min-height: 22px; }
.tree-row > a, .tree-row > .dir { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.row-actions { display: none; margin-left: auto; }
.tree-row:hover > .row-actions, .tree-row:focus-within > .row-actions, .files-head:hover .icon-btn, .files-head:focus-within .icon-btn { display: inline-flex; }
.files-head .icon-btn { display: inline-flex; }
button.icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  padding: 0;
  background: transparent;
  color: #c8c8c8;
  font: 13px/1 Consolas, ui-monospace, monospace;
}
button.icon-btn:hover { background: #333; color: white; }
.create-pop, .rename-pop {
  position: absolute;
  z-index: 5;
  left: 8px;
  right: 8px;
  top: 100%;
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 22px 8px 8px;
  background: #252526;
  border: 1px solid #3c3c3c;
  box-shadow: 0 12px 32px rgba(0, 0, 0, 0.35);
}
.create-pop input, .rename-pop input { width: 100%; flex: 1 0 100%; background: #1e1e1e; color: #d4d4d4; border: 1px solid #3c3c3c; }
.pop-x {
  position: absolute;
  top: 3px;
  right: 3px;
  width: 16px;
  height: 16px;
  padding: 0;
  background: transparent;
  color: #f14c4c;
  font: 14px/1 Consolas, ui-monospace, monospace;
}
.pop-x:hover { background: #f14c4c; color: white; }
.ghost-field { position: relative; display: flex; min-width: 0; }
.ghost-line { flex: 1 0 100%; background: #1e1e1e; }
.ghost-block { flex: 1; min-height: 0; overflow: hidden; }
.ghost-command { flex: 1; background: #07110e; border: 1px solid #245c48; border-radius: 6px; }
.ghost-face {
  position: absolute;
  z-index: 1;
  inset: 0;
  overflow: hidden;
  pointer-events: none;
  color: #8d8d8d;
  white-space: pre;
}
.ghost-block .ghost-face { white-space: pre-wrap; padding: 16px 18px; font: 14px/1.5 Consolas, ui-monospace, monospace; }
.ghost-command .ghost-face, .ghost-line .ghost-face { padding: 8px 10px; font: 14px/1.45 Consolas, ui-monospace, monospace; }
.ghost-field input, .ghost-field textarea { position: relative; z-index: 2; background: transparent; width: 100%; }
.hl {
  position: absolute;
  z-index: 2;
  top: 16px;
  left: 18px;
  margin: 0;
  padding: 0;
  overflow: visible;
  pointer-events: none;
  white-space: pre-wrap;
  overflow-wrap: break-word;
  tab-size: 2;
  font: 14px/1.5 Consolas, ui-monospace, monospace;
  color: #d7efe6;
}
textarea.hl-input { z-index: 3; color: transparent; caret-color: #f4fff8; }
textarea.hl-input::selection, textarea.hl-input::-moz-selection { background: rgba(255, 77, 141, 0.35); color: transparent; }
.tok-comment { color: #8d7eaa; font-style: italic; }
.tok-keyword { color: #ff4d8d; }
.tok-key { color: #5ef2c4; }
.tok-string { color: #ffd56a; }
.tok-number { color: #7ee7ff; }
.tok-bool { color: #ff9a4a; }
.tok-punct { color: #c9b6ff; }
.ghost-line input { background: transparent; border: 1px solid #3c3c3c; color: #d4d4d4; padding: 8px 10px; font: 14px/1.45 Consolas, ui-monospace, monospace; }
.ghost-command input { border: 0; color: #f4fff9; padding: 8px 10px; font-family: Consolas, ui-monospace, monospace; }
.toasts {
  position: fixed;
  top: 16px;
  right: 16px;
  z-index: 40;
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: min(380px, calc(100% - 32px));
}
.toast {
  display: flex;
  gap: 12px;
  align-items: flex-start;
  padding: 12px 12px 12px 14px;
  background: #14241c;
  color: #e7f6ef;
  border: 1px solid #2c4a3e;
  border-left: 4px solid #5ef2c4;
  box-shadow: 0 12px 40px rgba(0, 0, 0, 0.35);
  transition: opacity 400ms ease;
}
.toast.error { background: #2a1717; border-color: #5a3030; border-left-color: #f14c4c; }
.toast span { flex: 1; }
.toast-out { opacity: 0; }
.modal-back {
  position: fixed;
  inset: 0;
  z-index: 30;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(0, 0, 0, 0.55);
}
.modal {
  width: min(420px, calc(100% - 32px));
  background: #1e1e1e;
  border: 1px solid #3c3c3c;
  padding: 22px;
  box-shadow: 0 24px 80px rgba(0, 0, 0, 0.45);
}
.modal h2 {
  margin: 0 0 8px;
  font-family: Palatino, "Palatino Linotype", Georgia, serif;
  font-size: 32px;
  font-weight: 500;
  color: white;
}
.modal p { margin: 0 0 8px; }
.modal-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 16px; }
body.landing, body.curriculum {
  display: block;
  height: auto;
  min-height: 100%;
  overflow: auto;
  background:
    radial-gradient(900px 420px at 85% -10%, rgba(94, 242, 196, 0.16), transparent 60%),
    #07110e;
  color: #e7f6ef;
}
body.landing header, body.curriculum header, .gate-bar {
  background: transparent;
  border-bottom: 1px solid rgba(94, 242, 196, 0.18);
  min-height: 56px;
  padding: 0 7vw;
}
.hero {
  min-height: calc(100vh - 56px);
  display: grid;
  grid-template-columns: minmax(0, 1.35fr) minmax(260px, 0.75fr);
  column-gap: 64px;
  align-content: end;
  padding: 8vh 7vw 10vh;
}
.hero .eyebrow, .hero h1, .hero .display, .hero .lane, .hero .lede, .hero .cta { grid-column: 1; }
.eyebrow {
  margin: 0 0 12px;
  color: #5ef2c4;
  letter-spacing: 0.16em;
  text-transform: uppercase;
  font-size: 12px;
}
.hero h1, .index-title {
  margin: 0;
  color: #f4fff9;
  font-family: Palatino, "Palatino Linotype", Georgia, serif;
  font-weight: 500;
  letter-spacing: -0.035em;
  line-height: 0.9;
}
.hero h1 { font-size: clamp(64px, 9vw, 112px); }
.display {
  max-width: 16ch;
  margin: 14px 0 0;
  color: #d5efe4;
  font-family: Palatino, "Palatino Linotype", Georgia, serif;
  font-size: clamp(28px, 3vw, 40px);
  line-height: 1.15;
}
.lane {
  width: 180px;
  height: 2px;
  margin: 22px 0;
  background: #5ef2c4;
  box-shadow: 0 0 18px #5ef2c4;
}
.lede { max-width: 42rem; margin: 0; color: #c7ddd2; font-size: 18px; line-height: 1.5; }
.cta {
  justify-self: start;
  margin-top: 28px;
  padding: 14px 22px;
  border-radius: 999px;
  background: #5ef2c4;
  color: #06211a;
  font-weight: 700;
  box-shadow: 0 0 0 1px rgba(94, 242, 196, 0.4), 0 10px 40px rgba(94, 242, 196, 0.18);
}
.cta:hover { background: #8cf7d6; text-decoration: none; }
.outcomes { grid-column: 2; grid-row: 1 / span 6; align-self: center; margin: 0; padding: 0; list-style: none; }
.outcomes li, .lesson-index a {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 16px;
  align-items: baseline;
  padding: 18px 0;
  border-top: 1px solid rgba(94, 242, 196, 0.35);
}
.outcomes span, .lesson-index span {
  color: #5ef2c4;
  font-family: Consolas, ui-monospace, monospace;
  letter-spacing: 0.08em;
}
.outcomes p { margin: 0; font-size: 18px; line-height: 1.35; }
.index { padding: 48px 7vw 80px; max-width: 880px; }
.index-title { font-size: clamp(48px, 6vw, 72px); }
.index h2 { margin: 36px 0 0; font-size: 13px; letter-spacing: 0.14em; text-transform: uppercase; color: #5ef2c4; }
.lesson-index { list-style: none; margin: 12px 0 0; padding: 0; }
.lesson-index a { color: #f4fff9; font-size: 22px; }
.lesson-index a:hover { text-decoration: none; color: #5ef2c4; }
@media (max-width: 800px) {
  .hero { grid-template-columns: 1fr; min-height: 0; }
  .hero .outcomes { grid-column: 1; grid-row: auto; margin-top: 36px; }
}
.branch-chip, .release, .commit {
  border: 1px solid #3c3c3c;
  background: #1e1e1e;
  color: #d4d4d4;
  border-radius: 999px;
  padding: 2px 10px;
  font-family: Consolas, ui-monospace, monospace;
  font-size: 12px;
}
.release, .commit { background: #5ef2c4; color: #06211a; border-color: #5ef2c4; font-family: inherit; font-weight: 700; }
.score-chip { color: #9aa0a6; font-size: 12px; }
.rank-line { color: #5ef2c4; font-family: Consolas, ui-monospace, monospace; }
.lesson-index a { grid-template-columns: auto 1fr auto; }
.lesson-index em { color: #9aa0a6; font-style: normal; font-size: 14px; }
.git-back { align-items: stretch; padding: 4vh 4vw; }
.git-window {
  width: min(1100px, 100%);
  height: min(78vh, 820px);
  display: grid;
  grid-template-columns: 240px 1fr;
  background: #101410;
  color: #d6ffe9;
  border: 1px solid #5ef2c4;
  border-radius: 12px;
  overflow: hidden;
}
.git-side { padding: 22px 16px; background: #07110e; border-right: 1px solid rgba(94, 242, 196, 0.35); }
.cuby { width: 96px; height: 112px; }
.git-hint { color: #5ef2c4; font-family: Consolas, ui-monospace, monospace; line-height: 1.4; }
.git-term { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
.git-log { flex: 1; overflow: auto; padding: 16px 18px; font-family: Consolas, ui-monospace, monospace; font-size: 14px; }
.git-line { white-space: pre-wrap; margin: 0 0 6px; }
.git-line.cmd { color: #f4fff9; }
.git-line.err { color: #ffb4a8; }
.git-line.hint { color: #5ef2c4; }
.git-form { display: flex; gap: 8px; padding: 12px; border-top: 1px solid #1e3a2f; }
.git-form input[name="command"] {
  flex: 1;
  background: transparent;
  color: #f4fff9;
  border: 0;
  padding: 8px 10px;
  font-family: Consolas, ui-monospace, monospace;
}
"#;

const TOASTS: &str = r#"
function cdsStamp(event) {
  var now = new Date();
  var month = String(now.getMonth() + 1).padStart(2, "0");
  var day = String(now.getDate()).padStart(2, "0");
  event.detail.parameters.day = now.getFullYear() + "-" + month + "-" + day;
  event.detail.parameters.hour = String(now.getHours());
}
function cdsGhost() {
  return {
    value: "",
    init: function () { this.sync(); },
    sync: function () {
      var field = this.$el.querySelector("input, textarea");
      this.value = field ? field.value : "";
    },
    face: function () {
      var hint = this.$el.getAttribute("data-hint") || "";
      var typed = this.value ? this.value.length : 0;
      var opacity = hint.length === 0 ? 0 : Math.max(0, 1 - typed / hint.length);
      return "opacity:" + opacity.toFixed(3);
    }
  };
}
function cdsKonami() {
  var code = ["ArrowUp", "ArrowUp", "ArrowDown", "ArrowDown", "ArrowLeft", "ArrowRight", "ArrowLeft", "ArrowRight", "b", "a"];
  return {
    keys: [],
    press: function (event) {
      var target = event.target && event.target.tagName;
      if (target === "INPUT" || target === "TEXTAREA") return;
      var key = event.key && event.key.length === 1 ? event.key.toLowerCase() : event.key;
      this.keys.push(key);
      if (this.keys.length > code.length) this.keys.shift();
      var matched = this.keys.length === code.length && code.every(function (item, index) { return this.keys[index] === item; }, this);
      if (!matched) return;
      this.keys = [];
      var url = this.$el.getAttribute("data-konami");
      if (url && window.htmx) window.htmx.ajax("POST", url, { swap: "none" });
    }
  };
}
function cdsToasts() {
  return {
    seed: function () {
      var node = this.$root.querySelector("[data-live]");
      if (node) this.arm(node);
    },
    push: function (detail) {
      if (detail && detail.detail && detail.detail.text) detail = detail.detail;
      if (!detail || !detail.text) return;
      var kind = detail.kind || "error";
      var node = document.createElement("div");
      node.className = "toast " + kind;
      node.setAttribute("role", kind === "ok" ? "status" : "alert");
      node.setAttribute("data-live", "");
      var span = document.createElement("span");
      span.textContent = detail.text;
      var button = document.createElement("button");
      button.type = "button";
      button.className = "icon-btn";
      button.title = "Dismiss";
      button.textContent = "\u00d7";
      var self = this;
      button.addEventListener("click", function () { self.dismiss(node); });
      node.appendChild(span);
      node.appendChild(button);
      this.$root.appendChild(node);
      this.arm(node);
    },
    arm: function (node) {
      var self = this;
      window.setTimeout(function () { self.dismiss(node); }, 10000);
    },
    dismiss: function (node) {
      if (!node || node.getAttribute("data-gone") === "1") return;
      node.setAttribute("data-gone", "1");
      node.classList.add("toast-out");
      window.setTimeout(function () {
        if (node.parentNode) node.parentNode.removeChild(node);
      }, 400);
    }
  };
}
"#;

const SCRIPT: &str = r#"
function cdsBranchOpen() {
  var name = document.getElementById("branch-name");
  window.cdsBranchWas = name ? name.textContent : "";
  var box = document.querySelector("textarea[name=content]");
  window.cdsEditorSnap = box ? box.value : null;
}
function cdsBranchClose() {
  if (!window.cdsGitRefresh) return;
  var chip = document.getElementById("branch-chip");
  var now = chip ? chip.textContent.trim() : "";
  var was = (window.cdsBranchWas || "").trim();
  var celebrate = was === "dev" && now !== "" && now !== "dev";
  var box = document.querySelector("textarea[name=content]");
  var same = !box || box.value === window.cdsEditorSnap;
  window.cdsGitRefresh = false;
  if (!same) {
    if (celebrate && chip) {
      chip.classList.remove("step-next", "pulse-breathe");
      var point = chip.parentNode && chip.parentNode.querySelector(".cuby-point");
      if (point) point.remove();
      chip.classList.remove("branch-flash");
      void chip.offsetWidth;
      chip.classList.add("branch-flash");
    }
    return;
  }
  if (celebrate) sessionStorage.setItem("cdsBranchFlash", "1");
  window.location.reload();
}
function cdsToggleComment(area) {
  var prefix = area.getAttribute("data-comment") || "";
  if (!prefix) return;
  var value = area.value.replace(/\r\n/g, "\n");
  var start = area.selectionStart;
  var end = area.selectionEnd;
  var lineStart = value.lastIndexOf("\n", Math.max(0, start - 1)) + 1;
  var lineEnd = end;
  if (end > start && value.charAt(end - 1) === "\n") lineEnd = end - 1;
  var sliceEnd = value.indexOf("\n", lineEnd);
  if (sliceEnd === -1) sliceEnd = value.length;
  var lines = value.slice(lineStart, sliceEnd).split("\n");
  var token = prefix.slice(0, prefix.length - 1);
  function commented(line) {
    var index = 0;
    while (line.charAt(index) === " " || line.charAt(index) === "\t") index += 1;
    return line.slice(index).indexOf(token) === 0;
  }
  var meaningful = false;
  var all = true;
  for (var n = 0; n < lines.length; n++) {
    if (lines[n].trim() === "") continue;
    meaningful = true;
    if (!commented(lines[n])) all = false;
  }
  var removing = meaningful && all;
  var next = lines.map(function (line) {
    var index = 0;
    while (line.charAt(index) === " " || line.charAt(index) === "\t") index += 1;
    var lead = line.slice(0, index);
    var rest = line.slice(index);
    if (removing) {
      if (rest.indexOf(token) === 0) {
        rest = rest.slice(token.length);
        if (rest.charAt(0) === " ") rest = rest.slice(1);
      }
      return lead + rest;
    }
    return lead + prefix + rest;
  });
  var replaced = next.join("\n");
  area.value = value.slice(0, lineStart) + replaced + value.slice(sliceEnd);
  area.selectionStart = lineStart;
  area.selectionEnd = lineStart + replaced.length;
  area.dispatchEvent(new Event("input", { bubbles: true }));
}
var cdsHash = String.fromCharCode(35);
function cdsEsc(text) {
  return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}
function cdsSpan(kind, text) {
  if (!text) return "";
  return '<span class="tok-' + kind + '">' + cdsEsc(text) + '</span>';
}
function cdsReadQuoted(text, start) {
  var quote = text.charAt(start);
  var j = start + 1;
  while (j < text.length) {
    if (text.charAt(j) === "\\" && quote === '"') { j += 2; continue; }
    if (text.charAt(j) === quote) {
      if (quote === "'" && text.charAt(j + 1) === "'") { j += 2; continue; }
      return j + 1;
    }
    j += 1;
  }
  return text.length;
}
function cdsSplitYamlComment(line) {
  var quote = "";
  for (var i = 0; i < line.length; i++) {
    var ch = line.charAt(i);
    if (quote) {
      if (ch === "\\" && quote === '"') { i += 1; continue; }
      if (ch === quote) quote = "";
      continue;
    }
    if (ch === '"' || ch === "'") { quote = ch; continue; }
    if (ch === cdsHash) return [line.slice(0, i), line.slice(i)];
  }
  return [line, ""];
}
function cdsYamlScalar(text) {
  var i = 0;
  var out = "";
  while (i < text.length) {
    var ch = text.charAt(i);
    if (ch === " " || ch === "\t") { out += ch; i += 1; continue; }
    if (ch === '"' || ch === "'") {
      var end = cdsReadQuoted(text, i);
      out += cdsSpan("string", text.slice(i, end));
      i = end;
      continue;
    }
    if ("[]{},|>".indexOf(ch) >= 0) { out += cdsSpan("punct", ch); i += 1; continue; }
    var j = i;
    while (j < text.length && " \t,[]{}".indexOf(text.charAt(j)) < 0 && text.charAt(j) !== '"' && text.charAt(j) !== "'") j += 1;
    var word = text.slice(i, j);
    var low = word.toLowerCase();
    if (/^(?:true|false|yes|no|on|off|null|~)$/.test(low)) out += cdsSpan("bool", word);
    else if (/^-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?$/.test(word)) out += cdsSpan("number", word);
    else out += cdsEsc(word);
    i = j;
  }
  return out;
}
function cdsYamlCode(code) {
  var i = 0;
  var out = "";
  while (code.charAt(i) === " " || code.charAt(i) === "\t") i += 1;
  out += cdsEsc(code.slice(0, i));
  if (code.charAt(i) === "-" && (i + 1 >= code.length || code.charAt(i + 1) === " " || code.charAt(i + 1) === "\t")) {
    out += cdsSpan("punct", "-");
    i += 1;
    var spaces = i;
    while (code.charAt(i) === " " || code.charAt(i) === "\t") i += 1;
    out += cdsEsc(code.slice(spaces, i));
  }
  if (i >= code.length) return out;
  if (/^\s*(?:---|\.\.\.)\s*$/.test(code)) return cdsSpan("punct", code);
  if (code.charAt(i) === '"' || code.charAt(i) === "'") {
    var quoted = cdsReadQuoted(code, i);
    if (code.charAt(quoted) === ":") {
      out += cdsSpan("key", code.slice(i, quoted));
      out += cdsSpan("punct", ":");
      return out + cdsYamlScalar(code.slice(quoted + 1));
    }
  }
  var colon = code.indexOf(":", i);
  if (colon > i && /^[^\s:#\[\]\{\},]+$/.test(code.slice(i, colon))) {
    out += cdsSpan("key", code.slice(i, colon));
    out += cdsSpan("punct", ":");
    return out + cdsYamlScalar(code.slice(colon + 1));
  }
  return out + cdsYamlScalar(code.slice(i));
}
function cdsYamlIndent(line) {
  var n = 0;
  while (line.charAt(n) === " " || line.charAt(n) === "\t") n += 1;
  return n;
}
function cdsHighlightYaml(text) {
  var lines = text.split("\n");
  var out = [];
  var blockAt = -1;
  for (var i = 0; i < lines.length; i++) {
    var line = lines[i];
    if (blockAt >= 0) {
      var indent = cdsYamlIndent(line);
      if (line.trim() !== "" && indent <= blockAt) blockAt = -1;
      else { out.push(cdsSpan("string", line)); continue; }
    }
    var parts = cdsSplitYamlComment(line);
    out.push(cdsYamlCode(parts[0]) + (parts[1] ? cdsSpan("comment", parts[1]) : ""));
    if (/[|>][+-]?\s*$/.test(parts[0])) blockAt = cdsYamlIndent(line);
  }
  return out.join("\n");
}
function cdsHighlightSql(text) {
  var words = "select from where join left right full inner outer cross on and or not as case when then else end group by order limit offset with insert into update delete create replace view union all distinct is in exists between like ilike having over partition rows range unbounded preceding following current row coalesce cast try_cast count sum avg min max true false null using lateral window qualify recursive values set primary key references desc asc nulls first last filter within except intersect fetch row_number rank dense_rank lag lead ntile first_value last_value date_trunc current_date current_timestamp lower upper trim concat substring nullif greatest least abs round floor ceil ref source".split(" ");
  var keywords = {};
  for (var n = 0; n < words.length; n++) keywords[words[n]] = true;
  var i = 0;
  var out = "";
  while (i < text.length) {
    var ch = text.charAt(i);
    var next = text.charAt(i + 1);
    if (ch === "-" && next === "-") {
      var end = text.indexOf("\n", i);
      if (end < 0) end = text.length;
      out += cdsSpan("comment", text.slice(i, end));
      i = end;
      continue;
    }
    if (ch === "/" && next === "*") {
      var close = text.indexOf("*/", i + 2);
      var stop = close < 0 ? text.length : close + 2;
      out += cdsSpan("comment", text.slice(i, stop));
      i = stop;
      continue;
    }
    if (ch === "{" && next === cdsHash) {
      var jinja = text.indexOf(cdsHash + "}", i + 2);
      var done = jinja < 0 ? text.length : jinja + 2;
      out += cdsSpan("comment", text.slice(i, done));
      i = done;
      continue;
    }
    if (ch === "'" || ch === '"') {
      var qend = cdsReadQuoted(text, i);
      out += cdsSpan(ch === "'" ? "string" : "key", text.slice(i, qend));
      i = qend;
      continue;
    }
    if (ch === "{" && (next === "{" || next === "%")) { out += cdsSpan("punct", ch + next); i += 2; continue; }
    if ((ch === "}" || ch === "%") && next === "}") { out += cdsSpan("punct", ch + next); i += 2; continue; }
    if (/[0-9]/.test(ch)) {
      var num = i + 1;
      while (/[0-9]/.test(text.charAt(num))) num += 1;
      if (text.charAt(num) === "." && /[0-9]/.test(text.charAt(num + 1))) {
        num += 2;
        while (/[0-9]/.test(text.charAt(num))) num += 1;
      }
      out += cdsSpan("number", text.slice(i, num));
      i = num;
      continue;
    }
    if (/[A-Za-z_]/.test(ch)) {
      var wordEnd = i + 1;
      while (/[A-Za-z0-9_]/.test(text.charAt(wordEnd))) wordEnd += 1;
      var word = text.slice(i, wordEnd);
      out += keywords[word.toLowerCase()] ? cdsSpan("keyword", word) : cdsEsc(word);
      i = wordEnd;
      continue;
    }
    if ("(),.;=<>+-*/|".indexOf(ch) >= 0) { out += cdsSpan("punct", ch); i += 1; continue; }
    out += cdsEsc(ch);
    i += 1;
  }
  return out;
}
function cdsMoveHighlight(area) {
  var pre = area.parentNode && area.parentNode.querySelector(".hl");
  if (!pre) return;
  var style = window.getComputedStyle(area);
  var padX = parseFloat(style.paddingLeft) + parseFloat(style.paddingRight);
  pre.style.top = style.paddingTop;
  pre.style.left = style.paddingLeft;
  pre.style.width = Math.max(0, area.clientWidth - padX) + "px";
  pre.style.transform = "translate(" + (-area.scrollLeft) + "px," + (-area.scrollTop) + "px)";
}
function cdsPaintEditor(area) {
  var lang = area.getAttribute("data-lang") || "";
  if (lang !== "yaml" && lang !== "sql") return;
  var parent = area.parentNode;
  if (!parent) return;
  var pre = parent.querySelector(".hl");
  if (!pre) {
    pre = document.createElement("pre");
    pre.className = "hl";
    pre.setAttribute("aria-hidden", "true");
    parent.insertBefore(pre, area);
  }
  var value = area.value.replace(/\r\n/g, "\n");
  pre.innerHTML = lang === "yaml" ? cdsHighlightYaml(value) : cdsHighlightSql(value);
  area.classList.add("hl-input");
  cdsMoveHighlight(area);
}
(function () {
  if (sessionStorage.getItem("cdsBranchFlash") === "1") {
    sessionStorage.removeItem("cdsBranchFlash");
    var flashed = document.getElementById("branch-chip");
    if (flashed) flashed.classList.add("branch-flash");
  }
  document.addEventListener("keydown", function (event) {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey || event.key !== "/") return;
    var ide = document.getElementById("ide");
    var area = ide ? ide.querySelector("textarea") : null;
    if (!area || document.activeElement !== area) return;
    event.preventDefault();
    cdsToggleComment(area);
  });
  var yaml = document.querySelector(".yaml-check");
  if (yaml && !window.htmx) {
    yaml.addEventListener("click", function () {
      var form = yaml.closest("form");
      if (!form) return;
      form.setAttribute("action", yaml.getAttribute("hx-post"));
      form.submit();
    });
  }
  var box = document.getElementById("menu-toggle");
  var panes = document.getElementById("panes");
  var split = document.getElementById("split");
  var menuKey = "cds-ide-menu";
  var widthKey = "cds-ide-lesson-width";
  if (box && localStorage.getItem(menuKey) === "collapsed") box.checked = true;
  if (box) {
    box.addEventListener("change", function () {
      localStorage.setItem(menuKey, box.checked ? "collapsed" : "open");
    });
  }
  var engageForms = document.querySelectorAll(".engage form, .step-card form");
  for (var i = 0; i < engageForms.length; i++) {
    engageForms[i].addEventListener("submit", function (event) {
      var ide = document.getElementById("ide");
      var area = ide ? ide.querySelector("textarea") : null;
      if (!area || area.value === area.defaultValue || !area.form) return;
      event.preventDefault();
      event.stopImmediatePropagation();
      var pending = event.currentTarget;
      var body = new URLSearchParams(new FormData(area.form));
      fetch(area.form.action, { method: "POST", body: body, redirect: "manual" }).then(function (response) {
        if (response.ok || response.status === 303 || response.type === "opaqueredirect") {
          pending.submit();
        }
      });
    }, true);
  }
  var editorPane = document.getElementById("ide");
  var code = editorPane ? editorPane.querySelector("textarea") : null;
  if (code) {
    cdsPaintEditor(code);
    code.addEventListener("input", function () { cdsPaintEditor(code); });
    code.addEventListener("scroll", function () { cdsMoveHighlight(code); });
    if (window.ResizeObserver) new ResizeObserver(function () { cdsMoveHighlight(code); }).observe(code);
  }
  if (!split || !panes) return;
  var saved = localStorage.getItem(widthKey);
  if (saved) panes.style.gridTemplateColumns = saved + "px 6px minmax(280px, 1fr)";
  split.addEventListener("pointerdown", function (event) {
    event.preventDefault();
    var startX = event.clientX;
    var bounds = panes.getBoundingClientRect();
    var lesson = document.getElementById("lesson").getBoundingClientRect().width;
    function move(ev) {
      var next = lesson + (ev.clientX - startX);
      var max = bounds.width - 320;
      if (next < 240) next = 240;
      if (next > max) next = max;
      var width = Math.round(next);
      panes.style.gridTemplateColumns = width + "px 6px minmax(280px, 1fr)";
      localStorage.setItem(widthKey, String(width));
    }
    function up() {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    }
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  });
})();
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_keeps_a_collapsed_hint() {
        let html =
            render_markdown("<details>\n<summary>Hint</summary>\n\nUse worker_id.\n\n</details>");
        assert!(html.contains("<details>"));
        assert!(html.contains("<summary>Hint</summary>"));
        assert!(html.contains("worker_id"));
    }
}
