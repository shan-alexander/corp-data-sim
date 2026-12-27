use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;

use axum::Router;
use axum::extract::{Form, Path as UrlPath, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use serde::Deserialize;

use crate::error::IdeError;
use crate::html::{self, OpenBuffer, Page, PebbleNav};
use crate::lesson::{self, LoadedLesson};

pub const SNOWFLAKE_URL: &str = "http://127.0.0.1:8101";

#[derive(Clone)]
pub struct IdeConfig {
    pub repo: PathBuf,
    pub lessons_dir: PathBuf,
    pub curriculum: String,
    pub port: u16,
    pub lesson: Option<u16>,
    pub run_dir: PathBuf,
    pub run_label: String,
}

#[derive(Clone)]
pub struct AppState {
    pub repo: PathBuf,
    pub lessons_dir: PathBuf,
    pub curriculum: String,
    pub lesson: Option<u16>,
    pub run_dir: PathBuf,
    pub run_label: String,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(landing))
        .route("/assets/htmx.min.js", get(asset_htmx))
        .route("/assets/alpine.min.js", get(asset_alpine))
        .route("/assets/cuby.svg", get(asset_cuby))
        .route("/{curriculum}/lessons/{lesson}", get(lesson_page))
        .route(
            "/{curriculum}/lessons/{lesson}/save",
            axum::routing::post(save),
        )
        .route(
            "/{curriculum}/lessons/{lesson}/run",
            axum::routing::post(run),
        )
        .route(
            "/{curriculum}/lessons/{lesson}/engage",
            axum::routing::post(engage),
        )
        .route(
            "/{curriculum}/lessons/{lesson}/files",
            axum::routing::post(files),
        )
        .route(
            "/{curriculum}/lessons/{lesson}/tutorial",
            axum::routing::post(tutorial),
        )
        .route(
            "/{curriculum}/lessons/{lesson}/hint",
            axum::routing::post(hint),
        )
        .route(
            "/{curriculum}/lessons/{lesson}/yaml",
            axum::routing::post(yaml_check),
        )
        .route(
            "/{curriculum}/lessons/{lesson}/git",
            axum::routing::post(git_command),
        )
        .route("/{curriculum}/konami", axum::routing::post(konami))
        .route("/{curriculum}/", get(curriculum_index))
        .route("/{curriculum}", get(curriculum_redirect))
        .with_state(state)
}

pub async fn serve(config: &IdeConfig) -> Result<(), IdeError> {
    let state = AppState {
        repo: config.repo.clone(),
        lessons_dir: config.lessons_dir.clone(),
        curriculum: config.curriculum.clone(),
        lesson: config.lesson,
        run_dir: config.run_dir.clone(),
        run_label: config.run_label.clone(),
    };
    let app = router(state);
    let address = SocketAddr::from(([127, 0, 0, 1], config.port));
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Developer IDE at http://{address}/");
    println!("Snowflake stays at {SNOWFLAKE_URL}");
    axum::serve(listener, app)
        .await
        .map_err(|error| IdeError::Message(error.to_string()))?;
    Ok(())
}

pub fn block_on_serve(config: &IdeConfig) -> Result<(), IdeError> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(serve(config))
}

async fn asset_htmx() -> impl IntoResponse {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/javascript; charset=utf-8",
        )],
        include_str!("../assets/htmx.min.js"),
    )
}

async fn asset_cuby() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "image/svg+xml")],
        include_str!("../assets/cuby.svg"),
    )
}

async fn asset_alpine() -> impl IntoResponse {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/javascript; charset=utf-8",
        )],
        include_str!("../assets/alpine.min.js"),
    )
}

async fn konami(
    State(state): State<AppState>,
    UrlPath(course): UrlPath<CurriculumPath>,
) -> Response {
    let Some(curriculum_dir) = curriculum_home(&state, &course.curriculum) else {
        return fail(StatusCode::NOT_FOUND, "Unknown curriculum.");
    };
    let mut profile = crate::git::load_profile(&curriculum_dir).unwrap_or_default();
    let fresh = !profile.trophies.iter().any(|item| item == "konami");
    crate::git::grant(&mut profile, 15, Some("konami"));
    if crate::git::save_profile(&curriculum_dir, &profile).is_err() {
        return fail(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not save the trophy.",
        );
    }
    let text = if fresh {
        "Cuby heard the code. Trophy: Konami. 15 points."
    } else {
        "Cuby already kept that code."
    };
    Response::builder()
        .status(StatusCode::OK)
        .header("hx-reswap", "none")
        .header("hx-trigger", alert_trigger_kind("ok", text))
        .body(axum::body::Body::empty())
        .unwrap_or_else(|_| {
            fail(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not build the response.",
            )
        })
}

fn curriculum_home(state: &AppState, name: &str) -> Option<PathBuf> {
    let direct = state.repo.join("curriculum").join(name);
    if direct.join("lessons").is_dir() || direct.join("overview.md").is_file() {
        return Some(direct);
    }
    if name == state.curriculum {
        return state.lessons_dir.parent().map(Path::to_path_buf);
    }
    None
}

async fn landing(State(state): State<AppState>) -> impl IntoResponse {
    if let Some(lesson) = state.lesson {
        return Redirect::to(&format!("/{}/lessons/{lesson:02}", state.curriculum)).into_response();
    }
    Html(html::landing(&discover(&state), SNOWFLAKE_URL)).into_response()
}

async fn curriculum_redirect(UrlPath(curriculum): UrlPath<String>) -> impl IntoResponse {
    if !valid_curriculum_name(&curriculum) {
        return fail(StatusCode::NOT_FOUND, "Unknown curriculum.");
    }
    Redirect::to(&format!("/{curriculum}/")).into_response()
}

async fn curriculum_index(
    State(state): State<AppState>,
    UrlPath(curriculum): UrlPath<String>,
) -> Response {
    let Some(lessons_dir) = lessons_for(&state, &curriculum) else {
        return fail(StatusCode::NOT_FOUND, "Unknown curriculum.");
    };
    let card = overview_card(
        lessons_dir.parent().unwrap_or(lessons_dir.as_path()),
        &curriculum,
    );
    match lesson::list_lessons(&lessons_dir) {
        Ok(cards) => {
            let pairs: Vec<_> = cards
                .into_iter()
                .map(|item| {
                    let root = lessons_dir.join(&item.id);
                    let status = lesson_git_status(&root);
                    (item.id, item.title, status)
                })
                .collect();
            let progress =
                curriculum_progress(lessons_dir.parent().unwrap_or(lessons_dir.as_path()));
            Html(html::curriculum_index(
                &card,
                &pairs,
                &progress,
                SNOWFLAKE_URL,
            ))
            .into_response()
        }
        Err(error) => fail(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    }
}

#[derive(Deserialize)]
struct CoursePath {
    curriculum: String,
    lesson: String,
}

#[derive(Deserialize)]
struct CurriculumPath {
    curriculum: String,
}

fn open_course(
    state: &AppState,
    curriculum: &str,
    lesson: &str,
) -> Result<(u16, PathBuf), Response> {
    let Some(lessons_dir) = lessons_for(state, curriculum) else {
        return Err(fail(StatusCode::NOT_FOUND, "Unknown curriculum."));
    };
    let Some(number) = lesson::lesson_number(lesson) else {
        return Err(fail(StatusCode::NOT_FOUND, "Unknown lesson."));
    };
    Ok((number, lessons_dir))
}

#[derive(Deserialize)]
struct LessonQuery {
    pebble: Option<String>,
    file: Option<String>,
    saved: Option<String>,
    notice: Option<String>,
    alert: Option<String>,
    ok: Option<String>,
}

async fn lesson_page(
    State(state): State<AppState>,
    UrlPath(course): UrlPath<CoursePath>,
    Query(query): Query<LessonQuery>,
) -> Response {
    let (number, lessons_dir) = match open_course(&state, &course.curriculum, &course.lesson) {
        Ok(course) => course,
        Err(response) => return response,
    };
    let (notice, kind) = if let Some(alert) = query.alert.filter(|value| !value.is_empty()) {
        (alert, "error")
    } else if let Some(ok) = query.ok.filter(|value| !value.is_empty()) {
        (ok, "ok")
    } else {
        let text = notice_text(query.notice.as_deref(), query.saved.as_deref() == Some("1"));
        let kind = if text.is_empty() { "" } else { "ok" };
        (text, kind)
    };
    render(
        &state,
        &course.curriculum,
        &lessons_dir,
        number,
        query.pebble.as_deref(),
        query.file.as_deref(),
        "",
        &notice,
        kind,
    )
}

#[derive(Deserialize)]
struct SaveForm {
    path: String,
    content: String,
    pebble: Option<String>,
}

async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    UrlPath(course): UrlPath<CoursePath>,
    Form(form): Form<SaveForm>,
) -> Response {
    let (number, lessons_dir) = match open_course(&state, &course.curriculum, &course.lesson) {
        Ok(course) => course,
        Err(response) => return response,
    };
    let root = work_root(&lessons_dir, number);
    let back = lesson_target(
        &course.curriculum,
        number,
        form.pebble.as_deref(),
        None,
        None,
    );
    if let Some(message) = path_block(&lessons_dir, number, &root, &form.path) {
        return go(&headers, &back, Some(&message));
    }
    if let Err(error) = lesson::save_editable(&root, &form.path, &form.content) {
        return go(&headers, &back, Some(&error.to_string()));
    }
    let target = append_query(
        &lesson_target(
            &course.curriculum,
            number,
            form.pebble.as_deref(),
            Some(&form.path),
            None,
        ),
        "saved",
        "1",
    );
    go(&headers, &target, None)
}

#[derive(Deserialize)]
struct RunForm {
    pebble: Option<String>,
    path: Option<String>,
}

async fn run(
    State(state): State<AppState>,
    UrlPath(course): UrlPath<CoursePath>,
    Form(form): Form<RunForm>,
) -> Response {
    let (number, lessons_dir) = match open_course(&state, &course.curriculum, &course.lesson) {
        Ok(course) => course,
        Err(response) => return response,
    };
    let repo = state.repo.clone();
    let lessons_for_run = lessons_dir.clone();
    let output =
        match tokio::task::spawn_blocking(move || run_rbt(&repo, &lessons_for_run, number)).await {
            Ok(output) => output,
            Err(error) => format!("rbt did not finish. {error}"),
        };
    render(
        &state,
        &course.curriculum,
        &lessons_dir,
        number,
        form.pebble.as_deref(),
        form.path.as_deref(),
        &output,
        "",
        "",
    )
}

#[derive(Deserialize)]
struct EngageForm {
    pebble: String,
    action: String,
    helper: Option<String>,
}

async fn engage(
    State(state): State<AppState>,
    headers: HeaderMap,
    UrlPath(course): UrlPath<CoursePath>,
    Form(form): Form<EngageForm>,
) -> Response {
    let (number, lessons_dir) = match open_course(&state, &course.curriculum, &course.lesson) {
        Ok(course) => course,
        Err(response) => return response,
    };
    let loaded = match lesson::load_lesson(&lessons_dir, number) {
        Ok(Some(loaded)) => loaded,
        Ok(None) => return fail(StatusCode::NOT_FOUND, "Unknown lesson."),
        Err(error) => return fail(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    };
    let Some(index) = loaded
        .pebbles
        .iter()
        .position(|item| item.slug == form.pebble)
    else {
        return fail(StatusCode::NOT_FOUND, "Unknown pebble.");
    };
    let pebble = &loaded.pebbles[index];
    let root = work_root(&lessons_dir, number);
    let steps = lesson::progress(&root, &loaded.pebbles);
    let back = lesson_target(&course.curriculum, number, Some(&form.pebble), None, None);
    if steps[index] == lesson::Step::Locked {
        return go(
            &headers,
            &back,
            Some(&crate::steps::lock_message(&root, &loaded.pebbles, &steps)),
        );
    }
    if let Some(path) = pebble.path.as_deref()
        && let Some(message) = crate::steps::block_reason(&root, &loaded.pebbles, &steps, path)
    {
        return go(&headers, &back, Some(&message));
    }
    let effect = match form.action.as_str() {
        "start" => lesson::start_pebble(&root, pebble),
        "apply" => lesson::apply_helper(&root, pebble, form.helper.as_deref().unwrap_or("")),
        _ => {
            return go(&headers, &back, Some("Use start or apply for a pebble."));
        }
    };
    let effect = match effect {
        Ok(effect) => effect,
        Err(error) => return go(&headers, &back, Some(&error.to_string())),
    };
    let (path, notice) = match effect {
        lesson::EngageEffect::Started(path) => (path, "started"),
        lesson::EngageEffect::Already(path) => (path, "already"),
        lesson::EngageEffect::Applied { path, remaining } => {
            (path, if remaining { "applied-more" } else { "applied" })
        }
        lesson::EngageEffect::MarkerMissing(path) => (path, "marker"),
    };
    go(
        &headers,
        &lesson_target(
            &course.curriculum,
            number,
            Some(&form.pebble),
            Some(&path),
            Some(notice),
        ),
        None,
    )
}

#[derive(Deserialize)]
struct FileForm {
    action: String,
    path: Option<String>,
    dir: Option<String>,
    name: Option<String>,
    to: Option<String>,
    confirm: Option<String>,
    pebble: Option<String>,
}

async fn files(
    State(state): State<AppState>,
    headers: HeaderMap,
    UrlPath(course): UrlPath<CoursePath>,
    Form(form): Form<FileForm>,
) -> Response {
    let (number, lessons_dir) = match open_course(&state, &course.curriculum, &course.lesson) {
        Ok(course) => course,
        Err(response) => return response,
    };
    if !lesson::lesson_dir(&lessons_dir, number).is_dir() {
        return fail(StatusCode::NOT_FOUND, "Unknown lesson.");
    }
    let root = work_root(&lessons_dir, number);
    let back = lesson_target(
        &course.curriculum,
        number,
        form.pebble.as_deref(),
        None,
        None,
    );
    let (path, to) = file_paths(&form);
    if path.is_empty() || (form.action == "rename" && to.is_empty()) {
        return go(&headers, &back, Some("Name the file or folder."));
    }
    if let Some(message) = path_block(&lessons_dir, number, &root, &path) {
        return go(&headers, &back, Some(&message));
    }
    if form.action == "rename"
        && let Some(message) = path_block(&lessons_dir, number, &root, &to)
    {
        return go(&headers, &back, Some(&message));
    }
    let effect = match lesson::mutate_project(
        &root,
        &form.action,
        &path,
        Some(to.as_str()).filter(|value| !value.is_empty()),
        form.confirm.as_deref(),
    ) {
        Ok(effect) => effect,
        Err(error) => return go(&headers, &back, Some(&error.to_string())),
    };
    let file = (form.action == "touch" || form.action == "rename")
        .then_some(effect.path.as_str())
        .filter(|path| root.join(path).is_file());
    go(
        &headers,
        &lesson_target(
            &course.curriculum,
            number,
            form.pebble.as_deref(),
            file,
            Some(effect.notice),
        ),
        None,
    )
}

#[derive(Deserialize)]
struct TutorialForm {
    tutorial: String,
    pebble: Option<String>,
    file: Option<String>,
}

async fn tutorial(
    State(state): State<AppState>,
    headers: HeaderMap,
    UrlPath(course): UrlPath<CoursePath>,
    Form(form): Form<TutorialForm>,
) -> Response {
    let (number, lessons_dir) = match open_course(&state, &course.curriculum, &course.lesson) {
        Ok(course) => course,
        Err(response) => return response,
    };
    let dir = lesson::lesson_dir(&lessons_dir, number);
    if !dir.is_dir() {
        return fail(StatusCode::NOT_FOUND, "Unknown lesson.");
    }
    let back = lesson_target(
        &course.curriculum,
        number,
        form.pebble.as_deref(),
        form.file.as_deref(),
        None,
    );
    let on = form.tutorial == "on";
    if let Err(error) = crate::steps::store_tutorial(&dir, on) {
        return go(&headers, &back, Some(&error.to_string()));
    }
    let notice = if on { "tutorial-on" } else { "tutorial-off" };
    go(
        &headers,
        &lesson_target(
            &course.curriculum,
            number,
            form.pebble.as_deref(),
            form.file.as_deref(),
            Some(notice),
        ),
        None,
    )
}

#[derive(Deserialize)]
struct HintForm {
    action: String,
    pebble: String,
    step: String,
}

async fn hint(
    State(state): State<AppState>,
    headers: HeaderMap,
    UrlPath(course): UrlPath<CoursePath>,
    Form(form): Form<HintForm>,
) -> Response {
    let (number, lessons_dir) = match open_course(&state, &course.curriculum, &course.lesson) {
        Ok(course) => course,
        Err(response) => return response,
    };
    let loaded = match lesson::load_lesson(&lessons_dir, number) {
        Ok(Some(loaded)) => loaded,
        Ok(None) => return fail(StatusCode::NOT_FOUND, "Unknown lesson."),
        Err(error) => return fail(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    };
    let Some(pebble) = loaded.pebbles.iter().find(|item| item.slug == form.pebble) else {
        return fail(StatusCode::NOT_FOUND, "Unknown pebble.");
    };
    let Some(step) = pebble.steps.iter().find(|item| item.slug == form.step) else {
        return fail(StatusCode::NOT_FOUND, "Unknown step.");
    };
    let root = work_root(&lessons_dir, number);
    let states = lesson::progress(&root, &loaded.pebbles);
    let back = lesson_target(&course.curriculum, number, Some(&form.pebble), None, None);
    if let Some(message) =
        crate::steps::block_reason(&root, &loaded.pebbles, &states, &step.creates)
    {
        return go(&headers, &back, Some(&message));
    }
    let effect = match form.action.as_str() {
        "show" => crate::steps::show_next_hint(&root, step),
        "hide" => crate::steps::hide_last_hint(&root, step),
        _ => {
            return go(&headers, &back, Some("Use show or hide for a hint."));
        }
    };
    let effect = match effect {
        Ok(effect) => effect,
        Err(error) => return go(&headers, &back, Some(&error.to_string())),
    };
    let path = hint_path(&effect);
    let file = root.join(path).is_file().then_some(path);
    let notice = hint_notice(&effect);
    go(
        &headers,
        &lesson_target(
            &course.curriculum,
            number,
            Some(&form.pebble),
            file,
            Some(&notice),
        ),
        None,
    )
}

#[derive(Deserialize)]
struct YamlForm {
    path: String,
    content: String,
    pebble: Option<String>,
}

async fn yaml_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    UrlPath(course): UrlPath<CoursePath>,
    Form(form): Form<YamlForm>,
) -> Response {
    let (number, _lessons) = match open_course(&state, &course.curriculum, &course.lesson) {
        Ok(course) => course,
        Err(response) => return response,
    };
    let back = lesson_target(
        &course.curriculum,
        number,
        form.pebble.as_deref(),
        Some(form.path.trim()),
        None,
    );
    let name = form.path.trim();
    if !name.ends_with(".yaml") && !name.ends_with(".yml") {
        return stay(
            &headers,
            &back,
            "error",
            "Check YAML is for a .yaml or .yml file.",
        );
    }
    match yaml_problem(&form.content) {
        None => stay(&headers, &back, "ok", "YAML is valid."),
        Some(error) => stay(
            &headers,
            &back,
            "error",
            &format!("YAML is not valid. {error}"),
        ),
    }
}

fn yaml_problem(text: &str) -> Option<String> {
    if text.trim().is_empty() {
        return None;
    }
    serde_yaml::from_str::<serde_yaml::Value>(text)
        .err()
        .map(|error| error.to_string())
}

fn stay(headers: &HeaderMap, target: &str, kind: &str, text: &str) -> Response {
    if headers.get("hx-request").is_some() {
        return Response::builder()
            .status(StatusCode::OK)
            .header("hx-reswap", "none")
            .header("hx-trigger", alert_trigger_kind(kind, text))
            .body(axum::body::Body::empty())
            .unwrap_or_else(|_| {
                fail(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Could not build the response.",
                )
            });
    }
    let key = if kind == "ok" { "ok" } else { "alert" };
    Redirect::to(&append_query(target, key, &html::query_encode(text))).into_response()
}

fn lesson_target(
    curriculum: &str,
    number: u16,
    pebble: Option<&str>,
    file: Option<&str>,
    notice: Option<&str>,
) -> String {
    let mut parts = Vec::new();
    if let Some(pebble) = pebble.filter(|value| !value.is_empty()) {
        parts.push(format!("pebble={}", html::query_encode(pebble)));
    }
    if let Some(file) = file.filter(|value| !value.is_empty()) {
        parts.push(format!("file={}", html::query_encode(file)));
    }
    if let Some(notice) = notice.filter(|value| !value.is_empty()) {
        parts.push(format!("notice={notice}"));
    }
    let mut target = format!("/{curriculum}/lessons/{number:02}");
    if !parts.is_empty() {
        target.push('?');
        target.push_str(&parts.join("&"));
    }
    target
}

#[derive(Deserialize)]
struct GitForm {
    command: String,
    pebble: Option<String>,
    day: Option<String>,
    hour: Option<String>,
}

async fn git_command(
    State(state): State<AppState>,
    headers: HeaderMap,
    UrlPath(course): UrlPath<CoursePath>,
    Form(form): Form<GitForm>,
) -> Response {
    let (number, lessons_dir) = match open_course(&state, &course.curriculum, &course.lesson) {
        Ok(course) => course,
        Err(response) => return response,
    };
    let loaded = match lesson::load_lesson(&lessons_dir, number) {
        Ok(Some(loaded)) => loaded,
        Ok(None) => return fail(StatusCode::NOT_FOUND, "Unknown lesson."),
        Err(error) => return fail(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    };
    let root = work_root(&lessons_dir, number);
    let pebble_states = lesson::progress(&root, &loaded.pebbles);
    let gates = pebble_gates(&loaded, &pebble_states);
    let before = crate::git::load(&root);
    let outcome = {
        let next = crate::git::next_pebble(&gates, &before);
        let release = crate::git::release_ready(&gates, &before);
        crate::git::apply_command(
            &before,
            &form.command,
            &crate::git::GitContext {
                lesson: number,
                next_slug: next.map(|item| item.slug.as_str()),
                next_title: next.map(|item| item.title.as_str()).unwrap_or(""),
                release_ready: release,
            },
        )
    };
    if let Some(tier) = outcome.publish {
        let tier = match tier {
            crate::git::PublishTier::Dev => cds_world::MartTier::Dev,
            crate::git::PublishTier::Prod => cds_world::MartTier::Prod,
        };
        if let Err(error) = cds_world::publish_lesson_mart(&state.run_dir, number, tier) {
            return git_reply(
                &headers,
                &course,
                number,
                &form,
                &[("err".to_string(), error.to_string())],
                &before,
                &gates,
                &lessons_dir,
                false,
            );
        }
    }
    let refresh = outcome.dirty && lesson_refresh(&before, &outcome.state);
    if outcome.dirty {
        if let Err(error) = crate::git::save(&root, &outcome.state) {
            return fail(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string());
        }
    }
    if let Some(curriculum_dir) = lessons_dir.parent() {
        let _ = award_profile(
            curriculum_dir,
            number,
            &outcome,
            calendar_from(form.day.as_deref(), form.hour.as_deref()),
        );
    }
    let lines: Vec<_> = outcome
        .lines
        .iter()
        .map(|line| (line.kind.to_string(), line.text.clone()))
        .collect();
    git_reply(
        &headers,
        &course,
        number,
        &form,
        &lines,
        &outcome.state,
        &gates,
        &lessons_dir,
        refresh,
    )
}

fn lesson_refresh(before: &crate::git::GitState, after: &crate::git::GitState) -> bool {
    fn pushed(state: &crate::git::GitState) -> usize {
        state.commits.iter().filter(|commit| commit.pushed).count()
    }
    before.feature != after.feature
        || before.branch != after.branch
        || before.released != after.released
        || pushed(before) != pushed(after)
}

fn git_reply(
    headers: &HeaderMap,
    course: &CoursePath,
    number: u16,
    form: &GitForm,
    lines: &[(String, String)],
    state: &crate::git::GitState,
    gates: &[crate::git::PebbleGate],
    lessons_dir: &Path,
    refresh: bool,
) -> Response {
    let next = crate::git::next_pebble(gates, state);
    let release = crate::git::release_ready(gates, state);
    let hint = crate::git::hint(
        state,
        &crate::git::GitContext {
            lesson: number,
            next_slug: next.map(|item| item.slug.as_str()),
            next_title: next.map(|item| item.title.as_str()).unwrap_or(""),
            release_ready: release,
        },
    );
    if headers.get("hx-request").is_some() {
        let profile = lessons_dir
            .parent()
            .and_then(crate::git::load_profile)
            .unwrap_or_default();
        let mut response = Html(html::git_fragment(
            lines,
            &state.branch,
            profile.points,
            crate::git::rank(profile.points),
            &hint,
            profile.streak,
            profile.trophies.len(),
        ))
        .into_response();
        if refresh {
            response
                .headers_mut()
                .insert("x-cds-refresh", HeaderValue::from_static("1"));
        }
        return response;
    }
    let last = lines.last().map(|(_, text)| text.as_str()).unwrap_or(&hint);
    let target = lesson_target(
        &course.curriculum,
        number,
        form.pebble.as_deref(),
        None,
        None,
    );
    go(headers, &target, Some(last))
}

fn award_profile(
    curriculum_dir: &Path,
    lesson: u16,
    outcome: &crate::git::GitOutcome,
    calendar: Option<crate::git::Calendar>,
) -> Result<(), IdeError> {
    let scored = outcome.points > 0 || outcome.trophy.is_some();
    let pushed = outcome.publish == Some(crate::git::PublishTier::Dev);
    if !scored && calendar.is_none() {
        return Ok(());
    }
    let mut profile = crate::git::load_profile(curriculum_dir).unwrap_or_default();
    if scored {
        crate::git::grant(&mut profile, outcome.points, outcome.trophy);
    }
    if outcome.trophy == Some("first-branch") {
        let id = format!("{lesson:02}");
        if !profile.started.iter().any(|item| item == &id) {
            profile.started.push(id);
        }
    }
    if let Some(calendar) = calendar
        && (scored || pushed)
    {
        crate::git::apply_calendar(&mut profile, &calendar, pushed);
    }
    crate::git::save_profile(curriculum_dir, &profile)
}

fn calendar_from(day: Option<&str>, hour: Option<&str>) -> Option<crate::git::Calendar> {
    let day = day?.trim();
    if !crate::git::valid_day(day) {
        return None;
    }
    let hour: u32 = hour?.trim().parse().ok()?;
    if hour > 23 {
        return None;
    }
    Some(crate::git::Calendar {
        day: day.to_string(),
        hour,
    })
}

fn claim_deleted(run_dir: &Path, curriculum_dir: &Path) -> bool {
    let marker = run_dir.join("meta").join("identity-erasure.found");
    if !marker.is_file() {
        return false;
    }
    let mut profile = crate::git::load_profile(curriculum_dir).unwrap_or_default();
    if profile.trophies.iter().any(|item| item == "deleted-rows") {
        let _ = std::fs::remove_file(&marker);
        return false;
    }
    crate::git::grant(&mut profile, 20, Some("deleted-rows"));
    if crate::git::save_profile(curriculum_dir, &profile).is_err() {
        return false;
    }
    let _ = std::fs::remove_file(&marker);
    true
}

fn lesson_git_status(lesson: &Path) -> String {
    if !lesson.join(".cds/git.json").is_file() {
        return String::new();
    }
    let state = crate::git::load(lesson);
    if state.released {
        "Released".to_string()
    } else if state.feature.is_empty() {
        "On dev".to_string()
    } else {
        format!("On {}", state.branch)
    }
}

fn curriculum_progress(curriculum_dir: &Path) -> String {
    let Some(profile) = crate::git::load_profile(curriculum_dir) else {
        return String::new();
    };
    if profile.points == 0 && profile.trophies.is_empty() {
        return String::new();
    }
    let streak = if profile.streak >= 2 {
        format!(" · {}-day streak", profile.streak)
    } else {
        String::new()
    };
    format!(
        "{} · {} points · {} trophies{streak}",
        crate::git::rank(profile.points),
        profile.points,
        profile.trophies.len()
    )
}

fn hint_notice(effect: &crate::steps::HintEffect) -> String {
    match effect {
        crate::steps::HintEffect::Shown {
            chunk,
            remaining: true,
            ..
        } => format!("hint-more-{chunk}"),
        crate::steps::HintEffect::Shown {
            chunk,
            remaining: false,
            ..
        } => format!("hint-{chunk}"),
        crate::steps::HintEffect::Hidden { .. } => "hint-hidden".to_string(),
        crate::steps::HintEffect::Edited(_) => "hint-edited".to_string(),
        crate::steps::HintEffect::Complete(_) => "hint-done".to_string(),
        crate::steps::HintEffect::Absent(_) => "hint-none".to_string(),
    }
}

fn hint_path(effect: &crate::steps::HintEffect) -> &str {
    match effect {
        crate::steps::HintEffect::Shown { path, .. }
        | crate::steps::HintEffect::Hidden { path } => path,
        crate::steps::HintEffect::Edited(path)
        | crate::steps::HintEffect::Complete(path)
        | crate::steps::HintEffect::Absent(path) => path,
    }
}

fn render(
    state: &AppState,
    curriculum: &str,
    lessons_dir: &Path,
    number: u16,
    pebble: Option<&str>,
    file: Option<&str>,
    output: &str,
    notice: &str,
    kind: &str,
) -> Response {
    let loaded = match lesson::load_lesson(lessons_dir, number) {
        Ok(Some(loaded)) => loaded,
        Ok(None) if lesson::lesson_dir(lessons_dir, number).is_dir() => {
            return Html(html::readme_only(
                curriculum,
                &format!("{number:02}"),
                SNOWFLAKE_URL,
            ))
            .into_response();
        }
        Ok(None) => return fail(StatusCode::NOT_FOUND, "Unknown lesson."),
        Err(error) => return fail(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    };
    let root = work_root(lessons_dir, number);
    let ui = crate::steps::load_ui(&lesson::lesson_dir(lessons_dir, number));
    let mut notice = notice.to_string();
    let mut kind = kind.to_string();
    if notice.is_empty()
        && let Some(curriculum_dir) = lessons_dir.parent()
        && claim_deleted(&state.run_dir, curriculum_dir)
    {
        notice = "Cuby counted 33 DELETED rows. Trophy: Identity erasure. 20 points.".to_string();
        kind = "ok".to_string();
    }
    let open = match file.filter(|value| !value.is_empty()) {
        Some(rel) => match lesson::read_editable(&root, rel) {
            Ok(content) => Some(OpenBuffer {
                path: rel.replace('\\', "/"),
                content,
            }),
            Err(error) => {
                notice = error.to_string();
                kind = "error".to_string();
                None
            }
        },
        None => None,
    };
    let steps = lesson::progress(&root, &loaded.pebbles);
    let slug = pebble
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| continue_slug(&loaded.pebbles, &steps));
    if let Some(slug) = &slug
        && !loaded.pebbles.is_empty()
        && !loaded.pebbles.iter().any(|item| item.slug == *slug)
    {
        return fail(StatusCode::NOT_FOUND, "Unknown pebble.");
    }
    let prose_html = prose(&loaded, slug.as_deref(), &steps, &root);
    let git_state = crate::git::load(&root);
    let engage_html = engage_html(
        curriculum,
        &loaded,
        slug.as_deref(),
        &steps,
        &root,
        &git_state,
    );
    let cards = step_cards(&loaded, slug.as_deref(), &root, &steps);
    let steps_html = html::step_rail(
        curriculum,
        &loaded.id,
        slug.as_deref().unwrap_or(""),
        &cards,
        ui.tutorial,
    );
    let ready = ready_card_step(&loaded, slug.as_deref(), &cards);
    let branch_next = ready.is_some_and(|step| step.pass == crate::steps::PassRule::Branch);
    let highlight = ready
        .filter(|step| step.pass != crate::steps::PassRule::Branch && !step.creates.is_empty())
        .map(|step| step.creates.clone());
    let gates = pebble_gates(&loaded, &steps);
    let next = crate::git::next_pebble(&gates, &git_state);
    let release = crate::git::release_ready(&gates, &git_state);
    let hint = crate::git::hint(
        &git_state,
        &crate::git::GitContext {
            lesson: number,
            next_slug: next.map(|item| item.slug.as_str()),
            next_title: next.map(|item| item.title.as_str()).unwrap_or(""),
            release_ready: release,
        },
    );
    let profile = lessons_dir
        .parent()
        .and_then(crate::git::load_profile)
        .unwrap_or_default();
    let prefill = highlight
        .as_deref()
        .filter(|path| !root.join(path).exists())
        .map(str::to_string);
    let tree = lesson::file_tree(&root).unwrap_or_else(|_| loaded.tree.clone());
    let page = Page {
        curriculum: curriculum.to_string(),
        lesson_id: loaded.id.clone(),
        title: loaded.title.clone(),
        snowflake_url: SNOWFLAKE_URL.to_string(),
        prose_html,
        pebbles: loaded
            .pebbles
            .iter()
            .enumerate()
            .map(|(index, item)| PebbleNav {
                slug: item.slug.clone(),
                title: item.title.clone(),
                current: Some(item.slug.as_str()) == slug.as_deref(),
                present: model_present(&root, item),
                step: steps[index],
            })
            .collect(),
        tree,
        open,
        output: output.to_string(),
        notice,
        notice_kind: if kind.is_empty() {
            "ok".to_string()
        } else {
            kind
        },
        run_label: state.run_label.clone(),
        engage_html,
        steps_html,
        tutorial: ui.tutorial,
        highlight,
        prefill,
        git: html::GitChrome {
            branch: git_state.branch,
            rank: crate::git::rank(profile.points).to_string(),
            points: profile.points,
            hint,
            release,
            branch_next,
            trophies: profile.trophies.len(),
            streak: profile.streak,
        },
    };
    Html(html::workspace(&page)).into_response()
}

fn engage_html(
    curriculum: &str,
    loaded: &LoadedLesson,
    slug: Option<&str>,
    steps: &[lesson::Step],
    root: &std::path::Path,
    git_state: &crate::git::GitState,
) -> String {
    let Some(slug) = slug else {
        return String::new();
    };
    let Some(index) = loaded.pebbles.iter().position(|item| item.slug == slug) else {
        return String::new();
    };
    let pebble = &loaded.pebbles[index];
    let blocking = blocking_pebble(&loaded.pebbles, steps);
    let gates = pebble_gates(loaded, steps);
    let next = crate::git::next_pebble(&gates, git_state);
    let commit = next.is_some_and(|item| item.slug == slug)
        && !git_state.feature.is_empty()
        && git_state.branch == git_state.feature;
    html::engage_bar(
        curriculum,
        &loaded.id,
        &html::EngageView {
            task: pebble.task.label().to_string(),
            slug: pebble.slug.clone(),
            path: pebble.path.clone(),
            present: model_present(root, pebble),
            has_skeleton: pebble.skeleton.is_some(),
            opens: pebble.opens.clone(),
            helpers: pebble
                .helpers
                .iter()
                .map(|helper| helper.name.clone())
                .collect(),
            step: steps[index],
            blocking_title: blocking.map(|item| item.title.clone()),
            blocking_slug: blocking.map(|item| item.slug.clone()),
            model_locked: pebble.path.as_deref().is_some_and(|path| {
                crate::steps::block_reason(root, &loaded.pebbles, steps, path).is_some()
            }),
            commit,
        },
    )
}

fn ready_card_step<'a>(
    loaded: &'a LoadedLesson,
    slug: Option<&str>,
    cards: &[html::StepCard],
) -> Option<&'a crate::steps::StepDoc> {
    let card = cards
        .iter()
        .find(|card| card.state == lesson::Step::Ready)?;
    let pebble = loaded
        .pebbles
        .iter()
        .find(|pebble| Some(pebble.slug.as_str()) == slug)?;
    pebble.steps.iter().find(|step| step.slug == card.slug)
}

fn pebble_gates(loaded: &LoadedLesson, steps: &[lesson::Step]) -> Vec<crate::git::PebbleGate> {
    loaded
        .pebbles
        .iter()
        .zip(steps)
        .map(|(pebble, step)| crate::git::PebbleGate {
            slug: pebble.slug.clone(),
            title: pebble.title.clone(),
            passed: *step == lesson::Step::Passed,
        })
        .collect()
}

fn step_cards(
    loaded: &LoadedLesson,
    slug: Option<&str>,
    root: &std::path::Path,
    pebble_states: &[lesson::Step],
) -> Vec<html::StepCard> {
    let Some(slug) = slug else {
        return Vec::new();
    };
    let Some(index) = loaded.pebbles.iter().position(|item| item.slug == slug) else {
        return Vec::new();
    };
    if pebble_states.get(index).copied() == Some(lesson::Step::Locked) {
        return Vec::new();
    }
    let pebble = &loaded.pebbles[index];
    let states = crate::steps::step_states(root, &pebble.steps);
    pebble
        .steps
        .iter()
        .zip(states)
        .map(|(step, state)| {
            let shown = root
                .join(&step.creates)
                .is_file()
                .then(|| std::fs::read_to_string(root.join(&step.creates)).ok())
                .flatten()
                .map(|text| crate::steps::shown_chunks(&text).len())
                .unwrap_or(0);
            html::StepCard {
                slug: step.slug.clone(),
                name: step.name.clone(),
                description: step.description.clone(),
                learning_note: step.learning_note.clone(),
                state,
                hints: step.hints.len(),
                shown,
            }
        })
        .collect()
}

fn continue_slug(pebbles: &[lesson::PebbleDoc], steps: &[lesson::Step]) -> Option<String> {
    pebbles
        .iter()
        .zip(steps)
        .find(|(_, step)| **step == lesson::Step::Ready)
        .map(|(pebble, _)| pebble.slug.clone())
        .or_else(|| pebbles.last().map(|pebble| pebble.slug.clone()))
}

fn blocking_pebble<'a>(
    pebbles: &'a [lesson::PebbleDoc],
    steps: &[lesson::Step],
) -> Option<&'a lesson::PebbleDoc> {
    pebbles
        .iter()
        .zip(steps)
        .find(|(_, step)| **step != lesson::Step::Passed)
        .map(|(pebble, _)| pebble)
}

fn model_present(root: &std::path::Path, pebble: &lesson::PebbleDoc) -> bool {
    pebble
        .path
        .as_ref()
        .is_some_and(|rel| root.join(rel).is_file())
}

fn work_root(lessons_dir: &Path, number: u16) -> std::path::PathBuf {
    let dir = lesson::lesson_dir(lessons_dir, number);
    let ui = crate::steps::load_ui(&dir);
    crate::steps::progress_root(&dir, &ui)
}

fn path_block(
    lessons_dir: &Path,
    number: u16,
    root: &std::path::Path,
    path: &str,
) -> Option<String> {
    let loaded = lesson::load_lesson(lessons_dir, number).ok().flatten()?;
    let states = lesson::progress(root, &loaded.pebbles);
    crate::steps::block_reason(root, &loaded.pebbles, &states, path)
}

fn notice_text(code: Option<&str>, saved: bool) -> String {
    match code {
        Some("started") => {
            "Started the file. The lines marked TODO are yours to write.".to_string()
        }
        Some("already") => "That file is already in the project.".to_string(),
        Some("applied") => "Applied the hint.".to_string(),
        Some("applied-more") => {
            "Applied the hint. Another TODO with the same name is still in the file.".to_string()
        }
        Some("marker") => "That TODO is already gone from the file.".to_string(),
        Some("created") => "Created.".to_string(),
        Some("renamed") => "Renamed.".to_string(),
        Some("deleted") => "Deleted.".to_string(),
        Some(code) if let Some(chunk) = code.strip_prefix("hint-more-") => {
            format!("Inserted hint {chunk}. It sits at the top. Another chunk is still hidden.")
        }
        Some(code)
            if let Some(chunk) = code.strip_prefix("hint-")
                && !chunk.is_empty()
                && chunk.chars().all(|item| item.is_ascii_digit()) =>
        {
            format!("Inserted hint {chunk}. It sits at the top. Your text stays below it.")
        }
        Some("hint-hidden") => "Removed the untouched hint.".to_string(),
        Some("hint-edited") => "That hint was edited, so it stays in the file.".to_string(),
        Some("hint-done") => "Every hint chunk is already in the file.".to_string(),
        Some("hint-none") => "There is no hint chunk for this step.".to_string(),
        Some("tutorial-on") => "Tutorial is on. The current step is highlighted.".to_string(),
        Some("tutorial-off") => {
            "Tutorial is off. The step order still gates the lesson.".to_string()
        }
        _ if saved => "Saved.".to_string(),
        _ => String::new(),
    }
}

fn prose(
    loaded: &LoadedLesson,
    slug: Option<&str>,
    steps: &[lesson::Step],
    root: &std::path::Path,
) -> String {
    let mut html = html::render_markdown(&loaded.context_body);
    if let Some(slug) = slug
        && let Some(index) = loaded.pebbles.iter().position(|item| item.slug == slug)
    {
        html.push_str("<hr>");
        if steps[index] == lesson::Step::Locked {
            if let Some(blocking) = blocking_pebble(&loaded.pebbles, steps) {
                let (title, file) = if let Some(step) = crate::steps::ready_step(root, blocking) {
                    let file = step
                        .creates
                        .rsplit(['/', '\\'])
                        .next()
                        .unwrap_or(step.creates.as_str());
                    (step.name.as_str(), file)
                } else {
                    let file = blocking
                        .path
                        .as_deref()
                        .map(|path| path.rsplit(['/', '\\']).next().unwrap_or(path))
                        .unwrap_or("the earlier file");
                    (blocking.title.as_str(), file)
                };
                html.push_str(&html::locked_step(title, file));
            }
        } else {
            html.push_str(&html::render_markdown(&loaded.pebbles[index].body));
        }
    }
    html
}

fn run_rbt(repo: &Path, lessons_dir: &Path, lesson: u16) -> String {
    let project = lesson_project(repo, lessons_dir, lesson);
    let command = format!("rbt run -p {project} --format parquet");
    match Command::new("rbt")
        .current_dir(repo)
        .arg("run")
        .arg("-p")
        .arg(&project)
        .arg("--format")
        .arg("parquet")
        .output()
    {
        Ok(output) => {
            let mut text = format!("$ {command}\n");
            text.push_str(&String::from_utf8_lossy(&output.stdout));
            if !output.stderr.is_empty() {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&String::from_utf8_lossy(&output.stderr));
            }
            let code = output.status.code().unwrap_or(-1);
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&format!("exit {code}\n"));
            if text.len() > 100_000 {
                text.truncate(100_000);
                text.push_str("\n… output truncated\n");
            }
            text
        }
        Err(error) => format!("$ {command}\nCould not start rbt. {error}\n"),
    }
}

fn lesson_project(repo: &Path, lessons_dir: &Path, lesson: u16) -> String {
    let dir = lesson::lesson_dir(lessons_dir, lesson);
    dir.strip_prefix(repo)
        .map(|rel| rel.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| format!("curriculum/harborline/lessons/{lesson:02}"))
}

fn fail(status: StatusCode, message: &str) -> Response {
    (status, Html(html::fallback(message))).into_response()
}

fn go(headers: &HeaderMap, target: &str, alert: Option<&str>) -> Response {
    if headers.get("hx-request").is_some() {
        let builder = Response::builder().status(StatusCode::OK);
        let builder = if let Some(text) = alert {
            builder
                .header("hx-reswap", "none")
                .header("hx-trigger", alert_trigger(text))
        } else {
            builder.header("hx-redirect", target)
        };
        return builder.body(axum::body::Body::empty()).unwrap_or_else(|_| {
            fail(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not build the response.",
            )
        });
    }
    let location = match alert {
        Some(text) => append_query(target, "alert", &html::query_encode(text)),
        None => target.to_string(),
    };
    Redirect::to(&location).into_response()
}

fn alert_trigger(text: &str) -> String {
    alert_trigger_kind("error", text)
}

fn alert_trigger_kind(kind: &str, text: &str) -> String {
    let clean = text.replace(['\r', '\n'], " ");
    let escaped = clean.replace('\\', "\\\\").replace('"', "\\\"");
    let kind = if kind == "ok" { "ok" } else { "error" };
    format!(r#"{{"cds-alert":{{"kind":"{kind}","text":"{escaped}"}}}}"#)
}

fn append_query(target: &str, key: &str, value: &str) -> String {
    let join = if target.contains('?') { '&' } else { '?' };
    format!("{target}{join}{key}={value}")
}

fn file_paths(form: &FileForm) -> (String, String) {
    let given = form.path.as_deref().unwrap_or("").trim();
    let path = if given.is_empty() {
        join_rel(
            form.dir.as_deref().unwrap_or("").trim(),
            form.name.as_deref().unwrap_or("").trim(),
        )
    } else {
        given.to_string()
    };
    let to = if let Some(to) = form
        .to
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        to.to_string()
    } else if form.action == "rename" {
        let name = form.name.as_deref().unwrap_or("").trim();
        if name.is_empty() {
            String::new()
        } else {
            join_rel(parent_dir(&path), name)
        }
    } else {
        String::new()
    };
    (path, to)
}

fn join_rel(dir: &str, name: &str) -> String {
    let dir = dir.trim_matches('/');
    let name = name.trim_matches('/');
    match (dir.is_empty(), name.is_empty()) {
        (true, true) => String::new(),
        (true, false) => name.to_string(),
        (false, true) => dir.to_string(),
        (false, false) => format!("{dir}/{name}"),
    }
}

fn parent_dir(path: &str) -> &str {
    match path.rfind('/') {
        Some(index) => &path[..index],
        None => "",
    }
}

fn lessons_for(state: &AppState, name: &str) -> Option<PathBuf> {
    if !valid_curriculum_name(name) {
        return None;
    }
    let rooted = state.repo.join("curriculum").join(name).join("lessons");
    if rooted.is_dir() {
        return Some(rooted);
    }
    if name == state.curriculum && state.lessons_dir.is_dir() {
        return Some(state.lessons_dir.clone());
    }
    None
}

fn discover(state: &AppState) -> Vec<html::CurriculumCard> {
    let mut cards = Vec::new();
    let root = state.repo.join("curriculum");
    if let Ok(entries) = std::fs::read_dir(&root) {
        let mut dirs: Vec<_> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir() && path.join("lessons").is_dir())
            .collect();
        dirs.sort();
        for dir in dirs {
            let Some(name) = dir.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if valid_curriculum_name(name) {
                cards.push(overview_card(&dir, name));
            }
        }
    }
    if !cards.iter().any(|card| card.name == state.curriculum) && state.lessons_dir.is_dir() {
        let dir = state
            .lessons_dir
            .parent()
            .unwrap_or(state.lessons_dir.as_path());
        cards.push(overview_card(dir, &state.curriculum));
    }
    cards
}

fn overview_card(dir: &Path, name: &str) -> html::CurriculumCard {
    let text = std::fs::read_to_string(dir.join("overview.md")).unwrap_or_default();
    let matter = lesson::split_frontmatter(&text);
    html::CurriculumCard {
        name: name.to_string(),
        title: matter.title.clone().unwrap_or_else(|| name.to_string()),
        summary: front_value(&text, "summary").unwrap_or_default(),
        outcomes: matter
            .body
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect(),
    }
}

fn front_value(text: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    text.lines().find_map(|line| {
        line.strip_prefix(&prefix)
            .map(|value| value.trim().trim_matches('"').to_string())
    })
}

fn valid_curriculum_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|item| item.is_ascii_alphanumeric() || item == '-' || item == '_')
}

#[cfg(test)]
mod tests {
    use std::fs;

    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;

    fn repo_lessons() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../curriculum/harborline/lessons")
    }

    #[test]
    fn yaml_problem_accepts_a_mapping_and_rejects_a_broken_nest() {
        assert!(yaml_problem("").is_none());
        assert!(yaml_problem("# only a comment\n").is_none());
        assert!(yaml_problem("version: 2\nsources:\n  - name: sfdc\n").is_none());
        assert!(yaml_problem("sources: [\n").is_some());
    }

    #[tokio::test]
    async fn home_lists_lesson_one_and_the_workspace_is_split() {
        let lessons = repo_lessons();
        let state = AppState {
            repo: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
            lessons_dir: lessons,
            curriculum: "harborline".to_string(),
            lesson: None,
            run_dir: PathBuf::from("runs/harborline"),
            run_label: "runs/harborline".to_string(),
        };
        let app = router(state);
        let home = app
            .clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(home.status(), StatusCode::OK);
        let home = body(home).await;
        assert!(home.contains("Developer IDE"));
        assert!(home.contains("/harborline/"));
        assert!(home.contains("Enter the Harborline curriculum"));
        assert!(home.contains("Declare a source, stage the extract, and shape a mart."));
        assert!(home.contains("Salesforce, Workday, and NetSuite"));
        assert!(home.contains("http://127.0.0.1:8101"));

        let index = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/harborline/")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(index.status(), StatusCode::OK);
        let index = body(index).await;
        assert!(index.contains("People and accounts"));
        assert!(index.contains("/harborline/lessons/01"));
        assert!(index.contains("/harborline/lessons/02"));
        assert!(index.contains("Products and opportunities"));
        assert!(index.contains("/harborline/lessons/03"));
        assert!(index.contains("Subscriptions, ARR, and ASC 606"));

        let lesson = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/harborline/lessons/01")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(lesson.status(), StatusCode::OK);
        let lesson = body(lesson).await;
        assert!(lesson.contains(r#"id="menu""#));
        assert!(lesson.contains("pebbles-panel"));
        assert!(lesson.contains("files-panel"));
        assert!(lesson.contains("title=\"New file or folder\""));
        assert!(lesson.contains("title=\"Rename\""));
        assert!(lesson.contains("title=\"Delete\""));
        assert!(lesson.contains("Are you sure?"));
        assert!(!lesson.contains("path: 'rbt_project.yml'"));
        assert!(lesson.contains(r#"id="lesson""#));
        assert!(lesson.contains(r#"id="ide""#));
        assert!(lesson.contains(r#"id="menu-toggle""#));
        assert!(lesson.contains("Employees"));
        assert!(lesson.contains(r#"data-task="Write""#));
        assert!(lesson.contains("Declare the sources"));
        assert!(lesson.contains("New folder"));
        assert!(lesson.contains("New file"));
        assert!(lesson.contains("sources/sources.yaml"));
        assert!(lesson.contains("stg_workday_worker.sql"));
        assert!(lesson.contains("Open a SQL file from the menu."));
        assert!(lesson.contains("<details>"));
        assert!(lesson.contains("http://127.0.0.1:8101"));
        let sources_text =
            fs::read_to_string(repo_lessons().join("01/sources/sources.yaml")).unwrap_or_default();
        let sources_pass = sources_text.lines().any(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty()
                && !trimmed.starts_with('#')
                && trimmed.contains("hbl_analytics_prod_ingest")
        });
        if sources_pass {
            assert!(lesson.contains("Start dim_employee.sql"));
        } else {
            assert!(!lesson.contains("Start dim_employee.sql"));
        }
        assert!(!lesson.contains("database: hbl_analytics_prod_ingest"));
        assert!(!lesson.contains("<textarea"));

        let user = app
            .oneshot(
                Request::builder()
                    .uri("/harborline/lessons/01?pebble=02-user")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let user = body(user).await;
        assert!(user.contains("before this step"));
        assert!(user.contains(r#"data-step="locked""#));
        assert!(user.contains(">Users</a>"));
        assert!(!user.contains("A Salesforce user is a login"));
        assert!(!user.contains("Start dim_user.sql"));
    }

    #[tokio::test]
    async fn save_rejects_the_context_file_and_writes_sql() {
        let dir = tempfile::tempdir().unwrap();
        let lessons = dir.path().join("curriculum/lessons");
        let lesson = lessons.join("01");
        fs::create_dir_all(lesson.join("models/staging")).unwrap();
        fs::create_dir_all(lesson.join("pebbles")).unwrap();
        fs::write(lesson.join("context.md"), "# People\n").unwrap();
        fs::write(lesson.join("pebbles/01-employee.md"), "# Employees\n").unwrap();
        fs::write(lesson.join("rbt_project.yml"), "name: lesson\n").unwrap();
        fs::write(lesson.join("models/staging/stg.sql"), "select 1\n").unwrap();
        let state = AppState {
            repo: dir.path().to_path_buf(),
            lessons_dir: lessons,
            curriculum: "harborline".to_string(),
            lesson: None,
            run_dir: PathBuf::from("runs/harborline"),
            run_label: String::new(),
        };
        let app = router(state);
        let refused = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/01/save")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("path=context.md&content=nope&pebble="))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(refused.status(), StatusCode::SEE_OTHER);
        let refused_page = follow(&app, &refused).await;
        assert!(refused_page.contains("The IDE saves lesson SQL"));
        assert!(
            fs::read_to_string(lesson.join("context.md"))
                .unwrap()
                .contains("# People")
        );

        let saved = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/01/save")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from(
                        "path=models/marts/dim_employee.sql&content=select+1%0A&pebble=01-employee",
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(saved.status(), StatusCode::SEE_OTHER);
        let location = saved
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(location.contains("file=models/marts/dim_employee.sql"));
        let opened = app
            .oneshot(
                Request::builder()
                    .uri(location)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let opened = body(opened).await;
        assert!(opened.contains("select 1"));
        assert!(opened.contains("Saved."));
        assert!(opened.contains("Employees"));
        assert!(opened.contains(r#"id="lesson""#));
        assert!(opened.contains(r#"id="ide""#));
        assert!(opened.contains(r#"data-close="file""#));
    }

    #[tokio::test]
    async fn lesson_two_starts_on_the_product_pebble() {
        let state = AppState {
            repo: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
            lessons_dir: repo_lessons(),
            curriculum: "harborline".to_string(),
            lesson: None,
            run_dir: PathBuf::from("runs/harborline"),
            run_label: String::new(),
        };
        let app = router(state);
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/harborline/lessons/02")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let text = body(response).await;
        assert!(text.contains("Products and opportunities"));
        assert!(text.contains("Start a feature branch"));
        assert!(!text.contains("Start dim_product.sql"));
        assert!(text.contains("Open stg_sfdc_product.sql"));
        assert!(text.contains(r#"data-task="Fill""#));
        assert!(text.contains("<details>"));
        assert!(text.contains("is_flagship = 'true' AS is_flagship"));
        assert!(text.contains(r#"data-step="ready""#));
        assert!(!text.contains("fail_on_error"));
        assert!(!text.contains("unique_key: [product_key]"));

        let calendar = app
            .oneshot(
                Request::builder()
                    .uri("/harborline/lessons/02?pebble=02-calendar")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(calendar.status(), StatusCode::OK);
        let calendar = body(calendar).await;
        assert!(calendar.contains("Finish Start a feature branch"));
        assert!(calendar.contains(r#"data-step="locked""#));
        assert!(!calendar.contains("Start dim_date.sql"));
        assert!(!calendar.contains("generate_series"));
    }

    #[tokio::test]
    async fn git_checkout_records_a_feature_branch() {
        let dir = tempfile::tempdir().unwrap();
        let lessons = dir.path().join("curriculum/lessons");
        let lesson = lessons.join("01");
        fs::create_dir_all(lesson.join("pebbles")).unwrap();
        fs::write(lesson.join("context.md"), "# People\n").unwrap();
        fs::write(lesson.join("pebbles/01-employee.md"), "# Employees\n").unwrap();
        let state = AppState {
            repo: dir.path().to_path_buf(),
            lessons_dir: lessons,
            curriculum: "harborline".to_string(),
            lesson: None,
            run_dir: dir.path().join("runs"),
            run_label: String::new(),
        };
        let app = router(state);
        let posted = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/01/git")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("command=git+checkout+-b+feat/employees&pebble="))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(posted.status(), StatusCode::SEE_OTHER);
        let saved = fs::read_to_string(lesson.join(".cds/git.json")).unwrap();
        assert!(saved.contains("feat/employees"));
        let location = posted
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let page = app
            .oneshot(
                Request::builder()
                    .uri(location)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let page = body(page).await;
        assert!(page.contains("feat/employees"));
        assert!(page.contains("git-window"));
        assert!(page.contains("Cuby"));
    }

    #[tokio::test]
    async fn engage_starts_once_and_apply_fills_the_marker() {
        let dir = tempfile::tempdir().unwrap();
        let lessons = dir.path().join("curriculum/lessons");
        let lesson = lessons.join("02");
        fs::create_dir_all(lesson.join("pebbles")).unwrap();
        fs::write(
            lesson.join("context.md"),
            "---\ntitle: Deals\n---\n# Deals\n",
        )
        .unwrap();
        fs::write(
            lesson.join("pebbles/01-product.md"),
            "---\ntitle: Product\nmodel: dim_product\ntask: fill\nlayer: mart\nopens: models/staging/stg_sfdc_product.sql\n---\n# Product\n\nCast the flags.\n\n```sql skeleton\nSELECT\n    -- TODO: flags\nFROM {{ ref('stg_sfdc_product') }}\n```\n\n```sql helper flags\nis_flagship = 'true' AS is_flagship\n```\n",
        )
        .unwrap();
        fs::create_dir_all(lesson.join("models/staging")).unwrap();
        fs::write(
            lesson.join("models/staging/stg_sfdc_product.sql"),
            "select 1\n",
        )
        .unwrap();
        let state = AppState {
            repo: dir.path().to_path_buf(),
            lessons_dir: lessons,
            curriculum: "harborline".to_string(),
            lesson: None,
            run_dir: PathBuf::from("runs/harborline"),
            run_label: String::new(),
        };
        let app = router(state);
        let page = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/harborline/lessons/02")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let page = body(page).await;
        assert!(page.contains("Start dim_product.sql"));
        assert!(!page.contains("is_flagship = 'true'"));
        assert!(!page.contains("Apply flags"));

        let started = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/02/engage")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("pebble=01-product&action=start"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(started.status(), StatusCode::SEE_OTHER);
        let location = started
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(location.contains("notice=started"));
        assert!(location.contains("file=models/marts/dim_product.sql"));
        let opened = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(&location)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let opened = body(opened).await;
        assert!(opened.contains("Started the file."));
        assert!(opened.contains("-- TODO: flags"));
        assert!(opened.contains("Apply flags"));
        assert!(opened.contains("Open dim_product.sql"));
        assert!(!opened.contains("Start dim_product.sql"));

        let applied = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/02/engage")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("pebble=01-product&action=apply&helper=flags"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(applied.status(), StatusCode::SEE_OTHER);
        let location = applied
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(location.contains("notice=applied"));
        let filled = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(&location)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let filled = body(filled).await;
        assert!(filled.contains("Applied the hint."));
        assert!(filled.contains("is_flagship = 'true' AS is_flagship"));
        assert!(!filled.contains("-- TODO: flags"));

        let again = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/02/engage")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("pebble=01-product&action=start"))
                    .unwrap(),
            )
            .await
            .unwrap();
        let location = again
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(location.contains("notice=already"));
        let kept = fs::read_to_string(lesson.join("models/marts/dim_product.sql")).unwrap();
        assert!(kept.contains("is_flagship = 'true' AS is_flagship"));
        assert!(!kept.contains("-- TODO: flags"));

        let missing = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/02/engage")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("pebble=01-product&action=apply&helper=flags"))
                    .unwrap(),
            )
            .await
            .unwrap();
        let location = missing
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(location.contains("notice=marker"));
        let still = fs::read_to_string(lesson.join("models/marts/dim_product.sql")).unwrap();
        assert_eq!(still, kept);
    }

    #[tokio::test]
    async fn a_locked_pebble_cannot_be_started_or_saved() {
        let dir = tempfile::tempdir().unwrap();
        let lessons = dir.path().join("curriculum/lessons");
        let lesson = lessons.join("01");
        fs::create_dir_all(lesson.join("pebbles")).unwrap();
        fs::write(
            lesson.join("context.md"),
            "---\ntitle: People\n---\n# People\n",
        )
        .unwrap();
        fs::write(
            lesson.join("pebbles/01-employee.md"),
            "---\ntitle: Employees\nmodel: dim_employee\ntask: write\n---\n# Employees\n\nWrite the columns.\n\n```sql skeleton\nSELECT\n    -- TODO: columns\n```\n",
        )
        .unwrap();
        fs::write(
            lesson.join("pebbles/02-user.md"),
            "---\ntitle: Users\nmodel: dim_user\ntask: fill\n---\n# Users\n\nSecret hint stays hidden.\n\n```sql skeleton\nSELECT\n    -- TODO: key\n```\n\n```sql helper key\nemployee.employee_key\n```\n",
        )
        .unwrap();
        let state = AppState {
            repo: dir.path().to_path_buf(),
            lessons_dir: lessons,
            curriculum: "harborline".to_string(),
            lesson: None,
            run_dir: PathBuf::from("runs/harborline"),
            run_label: String::new(),
        };
        let app = router(state);
        let blocked = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/01/engage")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("pebble=02-user&action=start"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(blocked.status(), StatusCode::SEE_OTHER);
        let blocked = follow(&app, &blocked).await;
        assert!(blocked.contains("Finish Employees"));
        assert!(!lesson.join("models/marts/dim_user.sql").exists());

        let saved = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/01/save")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from(
                        "path=models/marts/dim_user.sql&content=select+1%0A&pebble=02-user",
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(saved.status(), StatusCode::SEE_OTHER);
        let saved_page = follow(&app, &saved).await;
        assert!(saved_page.contains("Finish Employees"));
        assert!(!lesson.join("models/marts/dim_user.sql").exists());

        let started = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/01/engage")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("pebble=01-employee&action=start"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(started.status(), StatusCode::SEE_OTHER);
        fs::write(
            lesson.join("models/marts/dim_employee.sql"),
            "select worker_id as employee_key\n",
        )
        .unwrap();
        let opened = app
            .oneshot(
                Request::builder()
                    .uri("/harborline/lessons/01?pebble=02-user")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let opened = body(opened).await;
        assert!(opened.contains("Start dim_user.sql"));
        assert!(opened.contains("Secret hint stays hidden."));
        assert!(!opened.contains("employee.employee_key"));
        assert!(opened.contains(r#"data-step="ready""#));
    }

    #[tokio::test]
    async fn files_can_be_created_and_the_brief_stays() {
        let dir = tempfile::tempdir().unwrap();
        let lessons = dir.path().join("curriculum/lessons");
        let lesson = lessons.join("01");
        fs::create_dir_all(lesson.join("pebbles")).unwrap();
        fs::write(lesson.join("context.md"), "# People\n").unwrap();
        fs::write(lesson.join("pebbles/01-employee.md"), "# Employees\n").unwrap();
        fs::write(lesson.join("rbt_project.yml"), "name: lesson\n").unwrap();
        let state = AppState {
            repo: dir.path().to_path_buf(),
            lessons_dir: lessons,
            curriculum: "harborline".to_string(),
            lesson: None,
            run_dir: PathBuf::from("runs/harborline"),
            run_label: String::new(),
        };
        let app = router(state);

        let folder = post(
            &app,
            "/harborline/lessons/01/files",
            "action=mkdir&path=sources&pebble=01-employee",
        )
        .await;
        assert_eq!(folder.status(), StatusCode::SEE_OTHER);
        assert!(lesson.join("sources").is_dir());

        let file = post(
            &app,
            "/harborline/lessons/01/files",
            "action=touch&path=sources/sources.yaml&pebble=01-employee",
        )
        .await;
        assert_eq!(file.status(), StatusCode::SEE_OTHER);
        assert!(lesson.join("sources/sources.yaml").is_file());
        let location = file.headers().get("location").unwrap().to_str().unwrap();
        assert!(location.contains("notice=created"));
        assert!(location.contains("file=sources/sources.yaml"));

        let duplicate = post(
            &app,
            "/harborline/lessons/01/files",
            "action=touch&path=sources/sources.yaml&pebble=01-employee",
        )
        .await;
        assert_eq!(duplicate.status(), StatusCode::SEE_OTHER);
        let duplicate_page = follow(&app, &duplicate).await;
        assert!(duplicate_page.contains("That file is already in the project."));

        let empty = post(
            &app,
            "/harborline/lessons/01/files",
            "action=touch&pebble=01-employee",
        )
        .await;
        assert_eq!(empty.status(), StatusCode::SEE_OTHER);
        let empty_page = follow(&app, &empty).await;
        assert!(empty_page.contains("Name the file or folder."));

        let hx = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/harborline/lessons/01/files")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .header("hx-request", "true")
                    .body(Body::from("action=touch&pebble=01-employee"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(hx.status(), StatusCode::OK);
        let trigger = hx.headers().get("hx-trigger").unwrap().to_str().unwrap();
        assert!(trigger.contains("Name the file or folder."));
        assert_eq!(
            hx.headers().get("hx-reswap").unwrap().to_str().unwrap(),
            "none"
        );

        let renamed = post(
            &app,
            "/harborline/lessons/01/files",
            "action=rename&path=sources/sources.yaml&to=sources/declared.yaml&pebble=01-employee",
        )
        .await;
        assert_eq!(renamed.status(), StatusCode::SEE_OTHER);
        assert!(lesson.join("sources/declared.yaml").is_file());
        assert!(!lesson.join("sources/sources.yaml").exists());

        let brief = post(
            &app,
            "/harborline/lessons/01/files",
            "action=delete&confirm=delete&path=context.md&pebble=01-employee",
        )
        .await;
        assert_eq!(brief.status(), StatusCode::SEE_OTHER);
        let brief_page = follow(&app, &brief).await;
        assert!(brief_page.contains("That path is part of the lesson brief."));
        assert!(lesson.join("context.md").is_file());

        let project = post(
            &app,
            "/harborline/lessons/01/files",
            "action=delete&confirm=delete&path=rbt_project.yml&pebble=01-employee",
        )
        .await;
        assert_eq!(project.status(), StatusCode::SEE_OTHER);
        assert!(lesson.join("rbt_project.yml").is_file());

        let pebble = post(
            &app,
            "/harborline/lessons/01/files",
            "action=delete&confirm=delete&path=pebbles/01-employee.md&pebble=01-employee",
        )
        .await;
        assert_eq!(pebble.status(), StatusCode::SEE_OTHER);
        assert!(lesson.join("pebbles/01-employee.md").is_file());

        let unconfirmed = post(
            &app,
            "/harborline/lessons/01/files",
            "action=delete&path=sources/declared.yaml&pebble=01-employee",
        )
        .await;
        assert_eq!(unconfirmed.status(), StatusCode::SEE_OTHER);
        let unconfirmed_page = follow(&app, &unconfirmed).await;
        assert!(unconfirmed_page.contains("Delete asks for a confirmation."));
        assert!(lesson.join("sources/declared.yaml").is_file());

        let removed = post(
            &app,
            "/harborline/lessons/01/files",
            "action=delete&confirm=delete&path=sources/declared.yaml&pebble=01-employee",
        )
        .await;
        assert_eq!(removed.status(), StatusCode::SEE_OTHER);
        assert!(!lesson.join("sources/declared.yaml").exists());

        let removed_dir = post(
            &app,
            "/harborline/lessons/01/files",
            "action=delete&confirm=delete&path=sources&pebble=01-employee",
        )
        .await;
        assert_eq!(removed_dir.status(), StatusCode::SEE_OTHER);
        assert!(!lesson.join("sources").exists());
    }

    #[tokio::test]
    async fn tutorial_highlights_the_step_and_a_comment_hint_does_not_pass() {
        let dir = tempfile::tempdir().unwrap();
        let lessons = dir.path().join("curriculum/lessons");
        let lesson = lessons.join("01");
        fs::create_dir_all(lesson.join("pebbles/01-employee")).unwrap();
        fs::write(lesson.join("context.md"), "# People\n").unwrap();
        fs::write(
            lesson.join("pebbles/01-employee.md"),
            "---\ntitle: Employees\nmodel: dim_employee\ntask: write\n---\n# Employees\n\nWrite it.\n\n```sql skeleton\nSELECT\n    -- TODO: columns\n```\n",
        )
        .unwrap();
        fs::write(
            lesson.join("pebbles/01-employee/01-sources.md"),
            "---\nname: Declare the sources\ndescription: Name the ingest database.\nlearning_note: The name stays.\ncreates: sources/sources.yaml\npass: contains\ncontains: hbl_analytics_prod_ingest\n---\n\n```hint\nversion: 2\nsources:\n  - name: sfdc\n```\n\n```hint\n    database: hbl_analytics_prod_ingest\n```\n",
        )
        .unwrap();
        fs::write(
            lesson.join("pebbles/01-employee/02-model.md"),
            "---\nname: Write the employee dimension\ndescription: One row per worker.\nlearning_note: Rename worker to employee.\ncreates: models/marts/dim_employee.sql\npass: clear\n---\n\n```hint\nworker_id AS employee_key\n```\n",
        )
        .unwrap();
        fs::write(
            lesson.join("pebbles/02-user.md"),
            "---\ntitle: Users\nmodel: dim_user\ntask: fill\n---\n# Users\n\nSecret hint stays hidden.\n",
        )
        .unwrap();
        let state = AppState {
            repo: dir.path().to_path_buf(),
            lessons_dir: lessons,
            curriculum: "harborline".to_string(),
            lesson: None,
            run_dir: PathBuf::from("runs/harborline"),
            run_label: String::new(),
        };
        let app = router(state);

        let early = post(
            &app,
            "/harborline/lessons/01/files",
            "action=touch&path=models/marts/dim_employee.sql&pebble=01-employee",
        )
        .await;
        assert_eq!(early.status(), StatusCode::SEE_OTHER);
        let early = follow(&app, &early).await;
        assert!(early.contains("Finish Declare the sources"));
        assert!(!lesson.join("models/marts/dim_employee.sql").exists());

        let quiet = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/harborline/lessons/01")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let quiet = body(quiet).await;
        assert!(quiet.contains("Declare the sources"));
        assert!(quiet.contains("Name the ingest database."));
        assert!(quiet.contains(r#"class="step-card ready""#));
        assert!(!quiet.contains("step-card ready step-next"));
        assert!(!quiet.contains(r#"class="file-create step-next""#));
        assert!(!quiet.contains("The name stays."));
        assert!(!quiet.contains("Show hint"));
        assert!(!quiet.contains("database: hbl_analytics_prod_ingest"));

        let enabled = post(
            &app,
            "/harborline/lessons/01/tutorial",
            "tutorial=on&pebble=01-employee",
        )
        .await;
        assert_eq!(enabled.status(), StatusCode::SEE_OTHER);
        let guided = follow(&app, &enabled).await;
        assert!(guided.contains("step-card ready step-next"));
        assert!(guided.contains(r#"class="icon-btn step-next""#));
        assert!(guided.contains("The name stays."));
        assert!(guided.contains("Show hint"));
        assert!(guided.contains("Tutorial is on."));
        assert!(guided.contains(r#"value="sources/sources.yaml""#));

        let shown = post(
            &app,
            "/harborline/lessons/01/hint",
            "action=show&pebble=01-employee&step=01-sources",
        )
        .await;
        assert_eq!(shown.status(), StatusCode::SEE_OTHER);
        let hinted = follow(&app, &shown).await;
        assert!(hinted.contains("Inserted hint 1."));
        assert!(hinted.contains("# version: 2"));
        assert!(hinted.contains("Show next hint"));
        let yaml = fs::read_to_string(lesson.join("sources/sources.yaml")).unwrap();
        assert!(yaml.contains("# cds-hint: 1"));
        assert!(!yaml.lines().any(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty()
                && !trimmed.starts_with('#')
                && trimmed.contains("hbl_analytics_prod_ingest")
        }));

        let users = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/harborline/lessons/01?pebble=02-user")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let users = body(users).await;
        assert!(users.contains("Finish Declare the sources"));
        assert!(!users.contains("Secret hint stays hidden."));

        let hidden = post(
            &app,
            "/harborline/lessons/01/hint",
            "action=hide&pebble=01-employee&step=01-sources",
        )
        .await;
        assert_eq!(hidden.status(), StatusCode::SEE_OTHER);
        let cleared = follow(&app, &hidden).await;
        assert!(cleared.contains("Removed the untouched hint."));
        let yaml = fs::read_to_string(lesson.join("sources/sources.yaml")).unwrap();
        assert!(!yaml.contains("cds-hint"));

        post(
            &app,
            "/harborline/lessons/01/hint",
            "action=show&pebble=01-employee&step=01-sources",
        )
        .await;
        fs::write(
            lesson.join("sources/sources.yaml"),
            "# cds-hint: 1\n# version: 2\n# sources:\n#   - name: edited\n# cds-hint-end: 1\n",
        )
        .unwrap();
        let kept = post(
            &app,
            "/harborline/lessons/01/hint",
            "action=hide&pebble=01-employee&step=01-sources",
        )
        .await;
        let kept_page = follow(&app, &kept).await;
        assert!(kept_page.contains("That hint was edited, so it stays in the file."));
        let yaml = fs::read_to_string(lesson.join("sources/sources.yaml")).unwrap();
        assert!(yaml.contains("name: edited"));

        let passed = post(
            &app,
            "/harborline/lessons/01/save",
            "path=sources/sources.yaml&content=database%3A+hbl_analytics_prod_ingest%0A&pebble=01-employee",
        )
        .await;
        assert_eq!(passed.status(), StatusCode::SEE_OTHER);
        let opened = follow(&app, &passed).await;
        assert!(opened.contains("Start dim_employee.sql"));
        assert!(opened.contains("Write the employee dimension"));

        let still = app
            .oneshot(
                Request::builder()
                    .uri("/harborline/lessons/01?pebble=02-user")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let still = body(still).await;
        assert!(still.contains("Finish Write the employee dimension"));
        assert!(!still.contains("Secret hint stays hidden."));
    }

    async fn post(app: &axum::Router, uri: &str, form: &str) -> axum::response::Response {
        app.clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(uri)
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from(form.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    async fn follow(app: &axum::Router, response: &axum::response::Response) -> String {
        let location = response
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap();
        let page = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(location)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        body(page).await
    }

    async fn body(response: axum::response::Response) -> String {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }
}
