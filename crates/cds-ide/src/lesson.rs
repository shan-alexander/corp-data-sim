use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::error::IdeError;

const MAX_SAVE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone)]
pub struct LessonCard {
    pub id: String,
    pub number: u16,
    pub title: String,
}

#[derive(Debug, Clone)]
pub struct PebbleDoc {
    pub slug: String,
    pub title: String,
    pub body: String,
    pub task: Task,
    pub path: Option<String>,
    pub opens: Option<String>,
    pub skeleton: Option<String>,
    pub helpers: Vec<Helper>,
    pub steps: Vec<crate::steps::StepDoc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    Write,
    Fill,
    Read,
}

impl Task {
    pub fn label(self) -> &'static str {
        match self {
            Task::Write => "Write",
            Task::Fill => "Fill",
            Task::Read => "Read",
        }
    }

    fn parse(value: Option<&str>) -> Self {
        match value.map(str::trim) {
            Some("read") => Task::Read,
            Some("fill") => Task::Fill,
            Some("write") => Task::Write,
            _ => Task::Write,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Helper {
    pub name: String,
    pub sql: String,
}

pub enum EngageEffect {
    Started(String),
    Already(String),
    Applied { path: String, remaining: bool },
    MarkerMissing(String),
}

/// Where a pebble or a step sits in the sequence. Filename order is the sequence.
/// A pebble with steps passes when every step passes. Otherwise its model file passes when no line starts with `-- TODO:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Locked,
    Ready,
    Passed,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub rel: Option<String>,
    pub children: Vec<Node>,
    pub directory: bool,
}

#[derive(Debug, Clone)]
pub struct LoadedLesson {
    pub id: String,
    pub title: String,
    pub context_body: String,
    pub pebbles: Vec<PebbleDoc>,
    pub tree: Vec<Node>,
}

/// Lessons the IDE can open. A directory counts when it has `context.md`.
pub fn list_lessons(lessons_dir: &Path) -> Result<Vec<LessonCard>, IdeError> {
    if !lessons_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut cards = Vec::new();
    for entry in fs::read_dir(lessons_dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let Some(number) = lesson_number(name) else {
            continue;
        };
        let context = entry.path().join("context.md");
        if !context.is_file() {
            continue;
        }
        let text = fs::read_to_string(&context)?;
        let matter = split_frontmatter(&text);
        let title = matter
            .title
            .or_else(|| heading(&matter.body))
            .unwrap_or_else(|| format!("Lesson {name}"));
        cards.push(LessonCard {
            id: format!("{number:02}"),
            number,
            title,
        });
    }
    cards.sort_by_key(|card| card.number);
    Ok(cards)
}

pub fn lesson_dir(lessons_dir: &Path, number: u16) -> PathBuf {
    lessons_dir.join(format!("{number:02}"))
}

pub fn load_lesson(lessons_dir: &Path, number: u16) -> Result<Option<LoadedLesson>, IdeError> {
    let dir = lesson_dir(lessons_dir, number);
    if !dir.is_dir() {
        return Ok(None);
    }
    let context_path = dir.join("context.md");
    if !context_path.is_file() {
        return Ok(None);
    }
    let context = split_frontmatter(&fs::read_to_string(&context_path)?);
    let title = context
        .title
        .or_else(|| heading(&context.body))
        .unwrap_or_else(|| format!("Lesson {number:02}"));
    let mut pebbles = Vec::new();
    let pebble_dir = dir.join("pebbles");
    if pebble_dir.is_dir() {
        let mut names = Vec::new();
        for entry in fs::read_dir(&pebble_dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if name.ends_with(".md") {
                names.push(name.to_string());
            }
        }
        names.sort();
        for name in names {
            let text = fs::read_to_string(pebble_dir.join(&name))?;
            let matter = split_frontmatter(&text);
            let slug = name.trim_end_matches(".md").to_string();
            let title = matter
                .title
                .or_else(|| heading(&matter.body))
                .unwrap_or_else(|| slug.clone());
            let (body, skeleton, helpers) = extract_sql_fences(&matter.body);
            let path = matter.creates.clone().or_else(|| {
                matter
                    .model
                    .as_ref()
                    .map(|model| model_sql_path(matter.layer.as_deref(), model))
            });
            let steps = crate::steps::load_steps(&pebble_dir, &slug)?;
            pebbles.push(PebbleDoc {
                slug,
                title,
                body,
                task: Task::parse(matter.task.as_deref()),
                path,
                opens: matter.opens,
                skeleton,
                helpers,
                steps,
            });
        }
    }
    Ok(Some(LoadedLesson {
        id: format!("{number:02}"),
        title,
        context_body: context.body,
        pebbles,
        tree: file_tree(&dir)?,
    }))
}

pub fn read_editable(lesson: &Path, rel: &str) -> Result<String, IdeError> {
    let path = editable_path(lesson, rel)?;
    if !path.is_file() {
        return Err(IdeError::Message(format!("No file at {rel}")));
    }
    Ok(fs::read_to_string(path)?)
}

pub fn save_editable(lesson: &Path, rel: &str, content: &str) -> Result<(), IdeError> {
    if content.len() > MAX_SAVE_BYTES {
        return Err(IdeError::Message(
            "That file is over 1 MiB. The IDE saves lesson SQL only.".to_string(),
        ));
    }
    let path = editable_path(lesson, rel)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    Ok(())
}

/// Lesson `.sql`, `.yml`, `.yaml`, and `.md`, plus `rbt_project.yml`. Context, pebbles, and `.cds` stay read-only.
pub fn editable_path(lesson: &Path, rel: &str) -> Result<PathBuf, IdeError> {
    let relative = relative_path(rel)?;
    if !is_editable(&relative) {
        return Err(IdeError::Message(
            "The IDE saves lesson SQL, YAML, and Markdown, plus rbt_project.yml. Context and pebbles stay as they are.".to_string(),
        ));
    }
    let lesson = lesson
        .canonicalize()
        .map_err(|_| IdeError::Message("The lesson directory is not on disk.".to_string()))?;
    let target = lesson.join(&relative);
    let anchor = nearest_existing_ancestor(&target)?;
    let anchor = anchor.canonicalize()?;
    if !anchor.starts_with(&lesson) {
        return Err(IdeError::Message(
            "That path leaves the lesson directory.".to_string(),
        ));
    }
    Ok(target)
}

pub fn split_frontmatter(text: &str) -> Matter {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(rest) = text.strip_prefix("---") else {
        return Matter::bare(text.trim().to_string());
    };
    let rest = rest
        .strip_prefix('\n')
        .or_else(|| rest.strip_prefix("\r\n"));
    let Some(rest) = rest else {
        return Matter::bare(text.trim().to_string());
    };
    let fence = rest.find("\n---").or_else(|| rest.find("\r\n---"));
    let Some(fence) = fence else {
        return Matter::bare(text.trim().to_string());
    };
    let header = &rest[..fence];
    let after = &rest[fence..];
    let body = after
        .trim_start_matches("\r\n---")
        .trim_start_matches("\n---")
        .trim_start_matches("---")
        .trim();
    let mut matter = Matter::bare(body.to_string());
    for line in header.lines() {
        if let Some(value) = line.strip_prefix("title:") {
            matter.title = Some(value.trim().trim_matches('"').to_string());
        }
        if let Some(value) = line.strip_prefix("model:") {
            matter.model = Some(value.trim().to_string());
        }
        if let Some(value) = line.strip_prefix("task:") {
            matter.task = Some(value.trim().to_string());
        }
        if let Some(value) = line.strip_prefix("layer:") {
            matter.layer = Some(value.trim().to_string());
        }
        if let Some(value) = line.strip_prefix("opens:") {
            matter.opens = Some(value.trim().to_string());
        }
        if let Some(value) = line.strip_prefix("creates:") {
            matter.creates = Some(value.trim().to_string());
        }
        if let Some(value) = line.strip_prefix("name:") {
            matter.name = Some(value.trim().to_string());
        }
        if let Some(value) = line.strip_prefix("description:") {
            matter.description = Some(value.trim().to_string());
        }
        if let Some(value) = line.strip_prefix("learning_note:") {
            matter.learning_note = Some(value.trim().to_string());
        }
        if let Some(value) = line.strip_prefix("pass:") {
            matter.pass = Some(value.trim().to_string());
        }
        if let Some(value) = line.strip_prefix("contains:") {
            matter.contains = Some(value.trim().to_string());
        }
    }
    matter
}

pub struct Matter {
    pub title: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub learning_note: Option<String>,
    pub model: Option<String>,
    pub task: Option<String>,
    pub layer: Option<String>,
    pub opens: Option<String>,
    pub creates: Option<String>,
    pub pass: Option<String>,
    pub contains: Option<String>,
    pub body: String,
}

impl Matter {
    fn bare(body: String) -> Self {
        Self {
            title: None,
            name: None,
            description: None,
            learning_note: None,
            model: None,
            task: None,
            layer: None,
            opens: None,
            creates: None,
            pass: None,
            contains: None,
            body,
        }
    }
}

pub fn start_pebble(lesson: &Path, pebble: &PebbleDoc) -> Result<EngageEffect, IdeError> {
    let Some(path) = pebble.path.as_deref() else {
        return Err(IdeError::Message(
            "This pebble does not create a file.".to_string(),
        ));
    };
    let Some(skeleton) = pebble.skeleton.as_deref() else {
        return Err(IdeError::Message("This pebble has no starter.".to_string()));
    };
    let target = editable_path(lesson, path)?;
    if target.is_file() {
        return Ok(EngageEffect::Already(path.to_string()));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut text = skeleton.to_string();
    if !text.ends_with('\n') {
        text.push('\n');
    }
    fs::write(target, text)?;
    Ok(EngageEffect::Started(path.to_string()))
}

pub fn apply_helper(
    lesson: &Path,
    pebble: &PebbleDoc,
    name: &str,
) -> Result<EngageEffect, IdeError> {
    let Some(path) = pebble.path.as_deref() else {
        return Err(IdeError::Message(
            "This pebble does not create a file.".to_string(),
        ));
    };
    let Some(helper) = pebble.helpers.iter().find(|helper| helper.name == name) else {
        return Err(IdeError::Message("Unknown hint.".to_string()));
    };
    let target = editable_path(lesson, path)?;
    if !target.is_file() {
        return Err(IdeError::Message(
            "Start the file before applying a hint.".to_string(),
        ));
    }
    let content = fs::read_to_string(&target)?;
    let Some(next) = replace_marker(&content, &helper.name, &helper.sql) else {
        return Ok(EngageEffect::MarkerMissing(path.to_string()));
    };
    fs::write(&target, &next)?;
    let marker = format!("-- TODO: {}", helper.name);
    let remaining = next.lines().any(|line| line.trim() == marker);
    Ok(EngageEffect::Applied {
        path: path.to_string(),
        remaining,
    })
}

pub fn extract_sql_fences(body: &str) -> (String, Option<String>, Vec<Helper>) {
    let mut prose = String::new();
    let mut skeleton = None;
    let mut helpers = Vec::new();
    let mut lines = body.lines();
    while let Some(line) = lines.next() {
        if let Some(kind) = fence_kind(line) {
            let mut block = String::new();
            for inner in lines.by_ref() {
                if inner.trim() == "```" {
                    break;
                }
                block.push_str(inner);
                block.push('\n');
            }
            match kind {
                FenceKind::Skeleton => skeleton = Some(block),
                FenceKind::Helper(name) => helpers.push(Helper { name, sql: block }),
            }
        } else {
            prose.push_str(line);
            prose.push('\n');
        }
    }
    (prose, skeleton, helpers)
}

enum FenceKind {
    Skeleton,
    Helper(String),
}

fn fence_kind(line: &str) -> Option<FenceKind> {
    let trimmed = line.trim();
    if trimmed == "```sql skeleton" {
        return Some(FenceKind::Skeleton);
    }
    let rest = trimmed.strip_prefix("```sql helper")?;
    let name = rest.trim();
    let name = if name.is_empty() { "todo" } else { name };
    Some(FenceKind::Helper(name.to_string()))
}

pub fn progress(lesson: &Path, pebbles: &[PebbleDoc]) -> Vec<Step> {
    let mut steps = Vec::with_capacity(pebbles.len());
    let mut open = true;
    for pebble in pebbles {
        let passed = pebble_passed(lesson, pebble);
        let step = if passed {
            Step::Passed
        } else if open {
            Step::Ready
        } else {
            Step::Locked
        };
        if !passed {
            open = false;
        }
        steps.push(step);
    }
    steps
}

pub fn pebble_passed(lesson: &Path, pebble: &PebbleDoc) -> bool {
    if !pebble.steps.is_empty() {
        return crate::steps::steps_passed(lesson, pebble);
    }
    let Some(rel) = pebble.path.as_deref() else {
        return true;
    };
    let Ok(text) = fs::read_to_string(lesson.join(rel)) else {
        return false;
    };
    !has_todo(&text)
}

pub fn has_todo(sql: &str) -> bool {
    sql.lines().any(|line| line.trim().starts_with("-- TODO:"))
}

fn replace_marker(content: &str, name: &str, sql: &str) -> Option<String> {
    let marker = format!("-- TODO: {name}");
    let mut found = false;
    let mut out = String::new();
    for line in content.lines() {
        if !found && line.trim() == marker {
            found = true;
            out.push_str(sql.trim_end());
            out.push('\n');
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    found.then_some(out)
}

fn model_sql_path(layer: Option<&str>, model: &str) -> String {
    let folder = match layer {
        Some("transform") => "transforms",
        Some("staging") => "staging",
        _ => "marts",
    };
    format!("models/{folder}/{model}.sql")
}

pub fn lesson_number(name: &str) -> Option<u16> {
    let number: u16 = name.parse().ok()?;
    if number == 0 || format!("{number:02}") != name && name != number.to_string() {
        return None;
    }
    Some(number)
}

fn heading(body: &str) -> Option<String> {
    body.lines().find_map(|line| {
        line.strip_prefix("# ")
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .map(str::to_string)
    })
}

pub(crate) fn file_tree(lesson: &Path) -> Result<Vec<Node>, IdeError> {
    let mut nodes = Vec::new();
    if lesson.join("rbt_project.yml").is_file() {
        nodes.push(Node {
            name: "rbt_project.yml".to_string(),
            rel: Some("rbt_project.yml".to_string()),
            children: Vec::new(),
            directory: false,
        });
    }
    let mut entries: Vec<_> = fs::read_dir(lesson)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name.starts_with('.') || name == "pebbles" || name == "rbt_project.yml" {
            continue;
        }
        if name == "context.md" || name == "README.md" {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            nodes.push(Node {
                name: name.to_string(),
                rel: Some(name.to_string()),
                children: walk_project(&entry.path(), name)?,
                directory: true,
            });
        } else if kind.is_file() && is_project_file(name) {
            nodes.push(Node {
                name: name.to_string(),
                rel: Some(name.to_string()),
                children: Vec::new(),
                directory: false,
            });
        }
    }
    Ok(nodes)
}

fn walk_project(dir: &Path, rel: &str) -> Result<Vec<Node>, IdeError> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    let mut nodes = Vec::new();
    for entry in entries {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let child_rel = format!("{rel}/{name}");
        let kind = entry.file_type()?;
        if kind.is_dir() {
            nodes.push(Node {
                name: name.to_string(),
                rel: Some(child_rel.clone()),
                children: walk_project(&entry.path(), &child_rel)?,
                directory: true,
            });
        } else if kind.is_file() && is_project_file(name) {
            nodes.push(Node {
                name: name.to_string(),
                rel: Some(child_rel),
                children: Vec::new(),
                directory: false,
            });
        }
    }
    Ok(nodes)
}

fn is_project_file(name: &str) -> bool {
    name.ends_with(".sql")
        || name.ends_with(".yml")
        || name.ends_with(".yaml")
        || name.ends_with(".md")
}

pub struct ProjectEffect {
    pub notice: &'static str,
    pub path: String,
}

pub fn mutate_project(
    root: &Path,
    action: &str,
    path: &str,
    to: Option<&str>,
    confirm: Option<&str>,
) -> Result<ProjectEffect, IdeError> {
    match action {
        "mkdir" => make_dir(root, path),
        "touch" => touch_file(root, path),
        "rename" => rename_path(root, path, to.unwrap_or("")),
        "delete" => delete_path(root, path, confirm),
        _ => Err(IdeError::Message(
            "Use mkdir, touch, rename, or delete.".to_string(),
        )),
    }
}

fn make_dir(root: &Path, path: &str) -> Result<ProjectEffect, IdeError> {
    let rel = relative_path(path)?;
    let text = rel.to_string_lossy().replace('\\', "/");
    if is_protected(&text) {
        return Err(IdeError::Message(
            "That folder is part of the lesson brief.".to_string(),
        ));
    }
    let target = root.join(&rel);
    if target.exists() {
        return Err(IdeError::Message(
            "That folder is already in the project.".to_string(),
        ));
    }
    fs::create_dir_all(&target)?;
    Ok(ProjectEffect {
        notice: "created",
        path: text,
    })
}

fn touch_file(root: &Path, path: &str) -> Result<ProjectEffect, IdeError> {
    let rel = relative_path(path)?;
    let text = rel.to_string_lossy().replace('\\', "/");
    let target = editable_path(root, &text)?;
    if target.exists() {
        return Err(IdeError::Message(
            "That file is already in the project.".to_string(),
        ));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&target, "")?;
    Ok(ProjectEffect {
        notice: "created",
        path: text,
    })
}

fn rename_path(root: &Path, path: &str, to: &str) -> Result<ProjectEffect, IdeError> {
    let from = relative_path(path)?;
    let dest = relative_path(to)?;
    let from_text = from.to_string_lossy().replace('\\', "/");
    let dest_text = dest.to_string_lossy().replace('\\', "/");
    if is_protected(&from_text) || is_protected(&dest_text) {
        return Err(IdeError::Message(
            "That path is part of the lesson brief.".to_string(),
        ));
    }
    let source = root.join(&from);
    if !source.exists() {
        return Err(IdeError::Message(format!("No file at {from_text}")));
    }
    let target = root.join(&dest);
    if target.exists() {
        return Err(IdeError::Message(
            "That name is already in the project.".to_string(),
        ));
    }
    if source.is_file() && !is_editable(&dest) {
        return Err(IdeError::Message(
            "The IDE saves lesson SQL, YAML, and Markdown, plus rbt_project.yml. Context and pebbles stay as they are.".to_string(),
        ));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(source, target)?;
    Ok(ProjectEffect {
        notice: "renamed",
        path: dest_text,
    })
}

fn delete_path(root: &Path, path: &str, confirm: Option<&str>) -> Result<ProjectEffect, IdeError> {
    if confirm != Some("delete") {
        return Err(IdeError::Message(
            "Delete asks for a confirmation.".to_string(),
        ));
    }
    let rel = relative_path(path)?;
    let text = rel.to_string_lossy().replace('\\', "/");
    if is_protected(&text) {
        return Err(IdeError::Message(
            "That path is part of the lesson brief.".to_string(),
        ));
    }
    let target = root.join(&rel);
    if target.is_dir() {
        let mut children = fs::read_dir(&target)?;
        if children.next().is_some() {
            return Err(IdeError::Message(
                "That folder still has files in it.".to_string(),
            ));
        }
        fs::remove_dir(&target)?;
    } else if target.is_file() {
        fs::remove_file(&target)?;
    } else {
        return Err(IdeError::Message(format!("No file at {text}")));
    }
    Ok(ProjectEffect {
        notice: "deleted",
        path: text,
    })
}

fn is_protected(rel: &str) -> bool {
    let text = rel.replace('\\', "/");
    text == "context.md"
        || text == "README.md"
        || text == "rbt_project.yml"
        || text == "pebbles"
        || text.starts_with("pebbles/")
        || text == ".cds"
        || text.starts_with(".cds/")
}

fn is_editable(path: &Path) -> bool {
    let text = path.to_string_lossy().replace('\\', "/");
    if text == "rbt_project.yml" {
        return true;
    }
    if is_protected(&text) {
        return false;
    }
    text.ends_with(".sql")
        || text.ends_with(".yml")
        || text.ends_with(".yaml")
        || text.ends_with(".md")
}

fn relative_path(rel: &str) -> Result<PathBuf, IdeError> {
    if rel.is_empty() || rel.contains('\0') {
        return Err(IdeError::Message("Missing path.".to_string()));
    }
    let path = Path::new(rel);
    if path.is_absolute() {
        return Err(IdeError::Message(
            "That path leaves the lesson directory.".to_string(),
        ));
    }
    let mut clean = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(IdeError::Message(
                    "That path leaves the lesson directory.".to_string(),
                ));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(IdeError::Message("Missing path.".to_string()));
    }
    Ok(clean)
}

fn nearest_existing_ancestor(path: &Path) -> Result<PathBuf, IdeError> {
    let mut cursor = path.to_path_buf();
    loop {
        if cursor.exists() {
            return Ok(cursor);
        }
        if !cursor.pop() {
            return Err(IdeError::Message(
                "That path leaves the lesson directory.".to_string(),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_lesson(root: &Path) {
        let lesson = root.join("01");
        fs::create_dir_all(lesson.join("models/staging")).unwrap();
        fs::create_dir_all(lesson.join("pebbles")).unwrap();
        fs::write(
            lesson.join("context.md"),
            "---\ntitle: People\n---\n# People\n\nHello\n",
        )
        .unwrap();
        fs::write(
            lesson.join("pebbles/01-employee.md"),
            "---\npebble: 1\ntitle: Employees\nmodel: dim_employee\n---\n# Employees\n",
        )
        .unwrap();
        fs::write(lesson.join("rbt_project.yml"), "name: lesson\n").unwrap();
        fs::write(
            lesson.join("models/staging/stg_workday_worker.sql"),
            "select 1\n",
        )
        .unwrap();
    }

    #[test]
    fn lists_and_loads_a_lesson() {
        let dir = tempfile::tempdir().unwrap();
        sample_lesson(dir.path());
        let cards = list_lessons(dir.path()).unwrap();
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].title, "People");
        let loaded = load_lesson(dir.path(), 1).unwrap().unwrap();
        assert_eq!(loaded.pebbles.len(), 1);
        assert!(!dir.path().join("01/models/marts/dim_employee.sql").exists());
        assert!(loaded.context_body.contains("Hello"));
    }

    #[test]
    fn save_writes_sql_and_refuses_the_brief() {
        let dir = tempfile::tempdir().unwrap();
        sample_lesson(dir.path());
        let lesson = lesson_dir(dir.path(), 1);
        save_editable(&lesson, "models/marts/dim_employee.sql", "select 1\n").unwrap();
        assert_eq!(
            read_editable(&lesson, "models/marts/dim_employee.sql").unwrap(),
            "select 1\n"
        );
        let loaded = load_lesson(dir.path(), 1).unwrap().unwrap();
        assert_eq!(
            loaded.pebbles[0].path.as_deref(),
            Some("models/marts/dim_employee.sql")
        );
        assert!(lesson.join("models/marts/dim_employee.sql").is_file());
        let refused = save_editable(&lesson, "context.md", "nope").unwrap_err();
        assert!(refused.to_string().contains("rbt_project.yml"));
        let escaped = save_editable(&lesson, "models/../../context.md", "nope").unwrap_err();
        assert!(escaped.to_string().contains("leaves the lesson"));
    }

    #[test]
    fn start_writes_once_and_apply_replaces_one_marker() {
        let dir = tempfile::tempdir().unwrap();
        let lesson = dir.path().join("02");
        fs::create_dir_all(lesson.join("pebbles")).unwrap();
        fs::write(
            lesson.join("context.md"),
            "---\ntitle: Deals\n---\n# Deals\n",
        )
        .unwrap();
        fs::write(
            lesson.join("pebbles/01-product.md"),
            "---\ntitle: Product\nmodel: dim_product\ntask: fill\nlayer: mart\n---\n# Product\n\nCast the flags.\n\n```sql skeleton\nSELECT\n    -- TODO: flags\nFROM {{ ref('stg_sfdc_product') }}\n```\n\n```sql helper flags\nis_flagship = 'true' AS is_flagship\n```\n",
        )
        .unwrap();
        let loaded = load_lesson(dir.path(), 2).unwrap().unwrap();
        let pebble = &loaded.pebbles[0];
        assert_eq!(pebble.task, Task::Fill);
        assert_eq!(pebble.path.as_deref(), Some("models/marts/dim_product.sql"));
        assert!(!pebble.body.contains("is_flagship"));
        assert!(!lesson.join("models/marts/dim_product.sql").exists());
        assert!(matches!(
            start_pebble(&lesson, pebble).unwrap(),
            EngageEffect::Started(_)
        ));
        let again = start_pebble(&lesson, pebble).unwrap();
        assert!(matches!(again, EngageEffect::Already(_)));
        let text = fs::read_to_string(lesson.join("models/marts/dim_product.sql")).unwrap();
        assert!(text.contains("-- TODO: flags"));
        let reloaded = load_lesson(dir.path(), 2).unwrap().unwrap();
        let applied = apply_helper(&lesson, &reloaded.pebbles[0], "flags").unwrap();
        assert!(matches!(
            applied,
            EngageEffect::Applied {
                remaining: false,
                ..
            }
        ));
        let text = fs::read_to_string(lesson.join("models/marts/dim_product.sql")).unwrap();
        assert!(text.contains("is_flagship = 'true' AS is_flagship"));
        assert!(!text.contains("-- TODO: flags"));
        let missing = apply_helper(&lesson, &reloaded.pebbles[0], "flags").unwrap();
        assert!(matches!(missing, EngageEffect::MarkerMissing(_)));
    }

    #[test]
    fn apply_fills_one_repeated_marker_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let lesson = dir.path();
        fs::create_dir_all(lesson.join("models/marts")).unwrap();
        fs::write(
            lesson.join("models/marts/fct_opportunity.sql"),
            "ON account\n    -- TODO: as-of\nON partner\n    -- TODO: as-of\n",
        )
        .unwrap();
        let pebble = PebbleDoc {
            slug: "04-as-of".to_string(),
            title: "As of".to_string(),
            body: String::new(),
            task: Task::Fill,
            path: Some("models/marts/fct_opportunity.sql".to_string()),
            opens: None,
            skeleton: None,
            helpers: vec![Helper {
                name: "as-of".to_string(),
                sql: "    AND account.is_valid_from <= opp.close_date\n".to_string(),
            }],
            steps: Vec::new(),
        };
        let first = apply_helper(lesson, &pebble, "as-of").unwrap();
        assert!(matches!(
            first,
            EngageEffect::Applied {
                remaining: true,
                ..
            }
        ));
        let text = fs::read_to_string(lesson.join("models/marts/fct_opportunity.sql")).unwrap();
        assert_eq!(text.matches("-- TODO: as-of").count(), 1);
        assert!(text.contains("ON partner"));
        let second = apply_helper(lesson, &pebble, "as-of").unwrap();
        assert!(matches!(
            second,
            EngageEffect::Applied {
                remaining: false,
                ..
            }
        ));
        let text = fs::read_to_string(lesson.join("models/marts/fct_opportunity.sql")).unwrap();
        assert!(!text.contains("-- TODO: as-of"));
        assert_eq!(text.matches("account.is_valid_from").count(), 2);
    }

    #[test]
    fn progress_opens_the_next_pebble_when_the_todo_lines_are_gone() {
        let dir = tempfile::tempdir().unwrap();
        let lesson = dir.path();
        let pebbles = vec![
            sample_pebble("01-employee", "models/marts/dim_employee.sql"),
            sample_pebble("02-user", "models/marts/dim_user.sql"),
            sample_pebble("03-contact", "models/marts/dim_contact.sql"),
        ];
        assert_eq!(
            progress(lesson, &pebbles),
            vec![Step::Ready, Step::Locked, Step::Locked]
        );
        fs::create_dir_all(lesson.join("models/marts")).unwrap();
        fs::write(
            lesson.join("models/marts/dim_employee.sql"),
            "select\n    -- TODO: columns\n",
        )
        .unwrap();
        assert_eq!(
            progress(lesson, &pebbles),
            vec![Step::Ready, Step::Locked, Step::Locked]
        );
        fs::write(
            lesson.join("models/marts/dim_employee.sql"),
            "select worker_id as employee_key\n",
        )
        .unwrap();
        assert_eq!(
            progress(lesson, &pebbles),
            vec![Step::Passed, Step::Ready, Step::Locked]
        );
        fs::write(
            lesson.join("models/marts/dim_user.sql"),
            "select user_id as user_key\n",
        )
        .unwrap();
        assert_eq!(
            progress(lesson, &pebbles),
            vec![Step::Passed, Step::Passed, Step::Ready]
        );
    }

    fn sample_pebble(slug: &str, path: &str) -> PebbleDoc {
        PebbleDoc {
            slug: slug.to_string(),
            title: slug.to_string(),
            body: String::new(),
            task: Task::Write,
            path: Some(path.to_string()),
            opens: None,
            skeleton: None,
            helpers: Vec::new(),
            steps: Vec::new(),
        }
    }

    #[test]
    fn lesson_number_accepts_the_directory_name() {
        assert_eq!(lesson_number("01"), Some(1));
        assert_eq!(lesson_number("1"), Some(1));
        assert_eq!(lesson_number("13"), Some(13));
        assert_eq!(lesson_number("00"), None);
        assert_eq!(lesson_number("lesson"), None);
    }
}
