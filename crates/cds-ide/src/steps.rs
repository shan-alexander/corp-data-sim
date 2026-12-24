//! Steps inside a pebble. Progress is derived from the files in the progress root.
//! See docs/adr/0014-lesson-steps.md.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::IdeError;
use crate::lesson::{self, PebbleDoc, Step};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepDoc {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub learning_note: String,
    pub creates: String,
    pub pass: PassRule,
    pub contains: Option<String>,
    pub hints: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassRule {
    Exists,
    Directory,
    Clear,
    Contains,
    Branch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonUi {
    pub tutorial: bool,
    pub root: String,
}

impl Default for LessonUi {
    fn default() -> Self {
        Self {
            tutorial: false,
            root: ".".to_string(),
        }
    }
}

pub enum HintEffect {
    Shown {
        path: String,
        chunk: usize,
        remaining: bool,
    },
    Hidden {
        path: String,
    },
    Edited(String),
    Complete(String),
    Absent(String),
}

pub fn load_steps(pebble_dir: &Path, slug: &str) -> Result<Vec<StepDoc>, IdeError> {
    let dir = pebble_dir.join(slug);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(&dir)? {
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
    let mut steps = Vec::new();
    for name in names {
        let text = fs::read_to_string(dir.join(&name))?;
        steps.push(parse_step(&name, &text));
    }
    Ok(steps)
}

pub fn step_states(root: &Path, steps: &[StepDoc]) -> Vec<Step> {
    let mut states = Vec::with_capacity(steps.len());
    let mut open = true;
    for step in steps {
        let passed = step_passed(root, step);
        let state = if passed {
            Step::Passed
        } else if open {
            Step::Ready
        } else {
            Step::Locked
        };
        if !passed {
            open = false;
        }
        states.push(state);
    }
    states
}

pub fn steps_passed(root: &Path, pebble: &PebbleDoc) -> bool {
    !pebble.steps.is_empty()
        && step_states(root, &pebble.steps)
            .iter()
            .all(|state| *state == Step::Passed)
}

pub fn ready_step<'a>(root: &Path, pebble: &'a PebbleDoc) -> Option<&'a StepDoc> {
    if pebble.steps.is_empty() {
        return None;
    }
    let states = step_states(root, &pebble.steps);
    pebble
        .steps
        .iter()
        .zip(states)
        .find(|(_, state)| *state == Step::Ready)
        .map(|(step, _)| step)
}

pub fn lock_message(root: &Path, pebbles: &[PebbleDoc], states: &[Step]) -> String {
    let Some((pebble, _)) = pebbles
        .iter()
        .zip(states)
        .find(|(_, state)| **state != Step::Passed)
    else {
        return "Finish the earlier pebble before this step.".to_string();
    };
    if let Some(step) = ready_step(root, pebble) {
        return format!("Finish {} before this step.", step.name);
    }
    format!("Finish {} before this step.", pebble.title)
}

pub fn block_reason(
    root: &Path,
    pebbles: &[PebbleDoc],
    states: &[Step],
    path: &str,
) -> Option<String> {
    let path = path.replace('\\', "/");
    let owner = pebbles.iter().enumerate().find(|(_, pebble)| {
        pebble.path.as_deref() == Some(path.as_str())
            || pebble
                .steps
                .iter()
                .any(|step| !step.creates.is_empty() && step.creates == path)
    })?;
    let (index, pebble) = owner;
    if states.get(index).copied() == Some(Step::Locked) {
        return Some(lock_message(root, pebbles, states));
    }
    if pebble.steps.is_empty() {
        return None;
    }
    let local = step_states(root, &pebble.steps);
    let owned = pebble
        .steps
        .iter()
        .zip(&local)
        .find(|(step, _)| !step.creates.is_empty() && step.creates == path)?;
    if *owned.1 == Step::Locked {
        Some(lock_message_for(pebble, &local))
    } else {
        None
    }
}

pub fn load_ui(lesson: &Path) -> LessonUi {
    let Ok(text) = fs::read_to_string(lesson.join(".cds/ui.json")) else {
        return LessonUi::default();
    };
    parse_ui(&text)
}

pub fn store_tutorial(lesson: &Path, tutorial: bool) -> Result<(), IdeError> {
    let mut ui = load_ui(lesson);
    ui.tutorial = tutorial;
    let dir = lesson.join(".cds");
    fs::create_dir_all(&dir)?;
    let root = json_escape(&ui.root);
    let flag = if tutorial { "true" } else { "false" };
    let body = format!("{{\n  \"tutorial\": {flag},\n  \"root\": \"{root}\"\n}}\n");
    fs::write(dir.join("ui.json"), body)?;
    Ok(())
}

pub fn progress_root(lesson: &Path, ui: &LessonUi) -> PathBuf {
    if ui.root.is_empty()
        || ui.root == "."
        || ui.root.contains("..")
        || Path::new(&ui.root).is_absolute()
    {
        return lesson.to_path_buf();
    }
    lesson.join(&ui.root)
}

pub fn show_next_hint(root: &Path, step: &StepDoc) -> Result<HintEffect, IdeError> {
    if step.pass == PassRule::Branch {
        return Err(IdeError::Message(
            "Click the branch line and run git checkout -b feat/<name>.".to_string(),
        ));
    }
    if step.hints.is_empty() {
        return Ok(HintEffect::Absent(step.creates.clone()));
    }
    if step.pass == PassRule::Directory {
        return Err(IdeError::Message(
            "This step creates a folder. Use New folder.".to_string(),
        ));
    }
    let path = lesson::editable_path(root, &step.creates)?;
    let existing = if path.is_file() {
        fs::read_to_string(&path)?
    } else {
        String::new()
    };
    let shown = shown_chunks(&existing);
    let Some(index) = (0..step.hints.len()).find(|index| !shown.contains(&(index + 1))) else {
        return Ok(HintEffect::Complete(step.creates.clone()));
    };
    let block = hint_block(&step.creates, index + 1, &step.hints[index]);
    let next = place_hint(&existing, &block);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, &next)?;
    Ok(HintEffect::Shown {
        path: step.creates.clone(),
        chunk: index + 1,
        remaining: index + 1 < step.hints.len(),
    })
}

pub fn hide_last_hint(root: &Path, step: &StepDoc) -> Result<HintEffect, IdeError> {
    if step.pass == PassRule::Branch {
        return Err(IdeError::Message(
            "The feature branch stays until you commit the lesson.".to_string(),
        ));
    }
    let path = lesson::editable_path(root, &step.creates)?;
    if !path.is_file() {
        return Ok(HintEffect::Absent(step.creates.clone()));
    }
    let text = fs::read_to_string(&path)?;
    let Some(number) = shown_chunks(&text).into_iter().max() else {
        return Ok(HintEffect::Absent(step.creates.clone()));
    };
    let Some(hint) = step.hints.get(number - 1) else {
        return Ok(HintEffect::Edited(step.creates.clone()));
    };
    let expected = hint_block(&step.creates, number, hint);
    let Some(stripped) = remove_block(&text, number, &expected) else {
        return Ok(HintEffect::Edited(step.creates.clone()));
    };
    fs::write(&path, stripped)?;
    Ok(HintEffect::Hidden {
        path: step.creates.clone(),
    })
}

pub fn shown_chunks(text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed
            .strip_prefix("# cds-hint:")
            .or_else(|| trimmed.strip_prefix("-- cds-hint:"))
        else {
            continue;
        };
        if trimmed.contains("cds-hint-end") {
            continue;
        }
        if let Ok(number) = rest.trim().parse::<usize>() {
            found.push(number);
        }
    }
    found
}

fn lock_message_for(pebble: &PebbleDoc, states: &[Step]) -> String {
    let name = pebble
        .steps
        .iter()
        .zip(states)
        .find(|(_, state)| **state == Step::Ready)
        .map(|(step, _)| step.name.as_str())
        .unwrap_or(pebble.title.as_str());
    format!("Finish {name} before this step.")
}

fn step_passed(root: &Path, step: &StepDoc) -> bool {
    let path = root.join(&step.creates);
    match step.pass {
        PassRule::Exists => path.exists(),
        PassRule::Directory => path.is_dir(),
        PassRule::Clear => fs::read_to_string(&path)
            .map(|text| !lesson::has_todo(&text))
            .unwrap_or(false),
        PassRule::Contains => {
            let Some(needle) = step.contains.as_deref() else {
                return path.exists();
            };
            fs::read_to_string(&path)
                .map(|text| substantive(&text).contains(needle))
                .unwrap_or(false)
        }
        PassRule::Branch => crate::git::feature_started(root),
    }
}

fn substantive(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("--") {
            continue;
        }
        out.push_str(trimmed);
        out.push('\n');
    }
    out
}

fn parse_step(filename: &str, text: &str) -> StepDoc {
    let matter = lesson::split_frontmatter(text);
    let (body, hints) = extract_hints(&matter.body);
    let _ = body;
    let pass = match matter.pass.as_deref().map(str::trim) {
        Some("directory") => PassRule::Directory,
        Some("clear") => PassRule::Clear,
        Some("contains") => PassRule::Contains,
        Some("branch") => PassRule::Branch,
        _ => PassRule::Exists,
    };
    StepDoc {
        slug: filename.trim_end_matches(".md").to_string(),
        name: matter
            .name
            .or(matter.title)
            .unwrap_or_else(|| filename.trim_end_matches(".md").to_string()),
        description: matter.description.unwrap_or_default(),
        learning_note: matter.learning_note.unwrap_or_default(),
        creates: matter.creates.unwrap_or_default(),
        pass,
        contains: matter.contains,
        hints,
    }
}

fn extract_hints(text: &str) -> (String, Vec<String>) {
    let mut body = String::new();
    let mut hints = Vec::new();
    let mut hint: Option<String> = None;
    for line in text.lines() {
        if hint.is_some() {
            if line.trim() == "```" {
                hints.push(hint.take().unwrap_or_default());
            } else if let Some(current) = hint.as_mut() {
                if !current.is_empty() {
                    current.push('\n');
                }
                current.push_str(line);
            }
            continue;
        }
        if line.trim().starts_with("```hint") {
            hint = Some(String::new());
            continue;
        }
        body.push_str(line);
        body.push('\n');
    }
    (body, hints)
}

fn comment_prefix(path: &str) -> &'static str {
    if path.ends_with(".sql") { "-- " } else { "# " }
}

fn hint_block(path: &str, number: usize, hint: &str) -> String {
    let prefix = comment_prefix(path);
    let mut out = format!("{prefix}cds-hint: {number}\n");
    for line in hint.trim_end().lines() {
        out.push_str(prefix);
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(&format!("{prefix}cds-hint-end: {number}\n"));
    out
}

/// Put the hint above text the student already wrote. A hint already at the top stays put.
fn place_hint(existing: &str, block: &str) -> String {
    let existing = existing.replace("\r\n", "\n");
    let mut block = block.replace("\r\n", "\n");
    if !block.ends_with('\n') {
        block.push('\n');
    }
    if existing.contains(block.trim_end()) {
        return existing;
    }
    let (hints, rest) = split_leading_hints(&existing);
    let mut next = hints;
    next.push_str(&block);
    if !rest.is_empty() {
        if !next.ends_with("\n\n") {
            next.push('\n');
        }
        next.push_str(&rest);
        if !next.ends_with('\n') {
            next.push('\n');
        }
    }
    next
}

fn split_leading_hints(text: &str) -> (String, String) {
    let mut rest = text.trim_start_matches('\n').to_string();
    let mut hints = String::new();
    while let Some(end) = leading_hint_end(&rest) {
        hints.push_str(&rest[..end]);
        if !hints.ends_with('\n') {
            hints.push('\n');
        }
        rest = rest[end..].trim_start_matches('\n').to_string();
    }
    (hints, rest)
}

fn leading_hint_end(text: &str) -> Option<usize> {
    let first = text.lines().next()?.trim();
    if first.contains("cds-hint-end:") {
        return None;
    }
    first
        .strip_prefix("# cds-hint:")
        .or_else(|| first.strip_prefix("-- cds-hint:"))?;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        offset += line.len();
        if line.contains("cds-hint-end:") {
            return Some(offset);
        }
    }
    None
}

fn remove_block(text: &str, number: usize, expected: &str) -> Option<String> {
    let normalized = text.replace("\r\n", "\n");
    let expected = expected.trim_end();
    let start = normalized.find(expected)?;
    let end = start + expected.len();
    let mut next = String::new();
    next.push_str(normalized[..start].trim_end_matches('\n'));
    if end < normalized.len() {
        let rest = normalized[end..].trim_start_matches('\n');
        if !next.is_empty() && !rest.is_empty() {
            next.push_str("\n\n");
        } else if !next.is_empty() {
            next.push('\n');
        }
        next.push_str(rest);
    } else if !next.is_empty() && !next.ends_with('\n') {
        next.push('\n');
    }
    let _ = number;
    Some(next)
}

fn parse_ui(text: &str) -> LessonUi {
    let tutorial = text.contains("\"tutorial\": true") || text.contains("\"tutorial\":true");
    let root = text
        .split("\"root\"")
        .nth(1)
        .and_then(|rest| rest.split('"').nth(1))
        .filter(|value| !value.is_empty())
        .unwrap_or(".")
        .to_string();
    LessonUi { tutorial, root }
}

fn json_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sources_step() -> StepDoc {
        StepDoc {
            slug: "01-sources".to_string(),
            name: "Declare the sources".to_string(),
            description: "Name the ingest database.".to_string(),
            learning_note: "The name stays.".to_string(),
            creates: "sources/sources.yaml".to_string(),
            pass: PassRule::Contains,
            contains: Some("hbl_analytics_prod_ingest".to_string()),
            hints: vec![
                "version: 2\nsources:\n  - name: sfdc\n".to_string(),
                "    database: hbl_analytics_prod_ingest\n".to_string(),
            ],
        }
    }

    #[test]
    fn a_comment_hint_does_not_pass_and_the_next_step_stays_locked() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let model = StepDoc {
            slug: "02-model".to_string(),
            name: "Write the employee dimension".to_string(),
            description: String::new(),
            learning_note: String::new(),
            creates: "models/marts/dim_employee.sql".to_string(),
            pass: PassRule::Clear,
            contains: None,
            hints: vec!["worker_id AS employee_key\n".to_string()],
        };
        let steps = vec![sources_step(), model];
        assert_eq!(step_states(root, &steps), vec![Step::Ready, Step::Locked]);
        let shown = show_next_hint(root, &steps[0]).unwrap();
        assert!(matches!(
            shown,
            HintEffect::Shown {
                chunk: 1,
                remaining: true,
                ..
            }
        ));
        assert_eq!(step_states(root, &steps), vec![Step::Ready, Step::Locked]);
        let text = fs::read_to_string(root.join("sources/sources.yaml")).unwrap();
        assert!(text.contains("# version: 2"));
        assert!(!substantive(&text).contains("hbl_analytics_prod_ingest"));
        fs::write(
            root.join("sources/sources.yaml"),
            format!("{text}\ndatabase: hbl_analytics_prod_ingest\n"),
        )
        .unwrap();
        assert_eq!(step_states(root, &steps), vec![Step::Passed, Step::Ready]);
    }

    #[test]
    fn hide_removes_an_untouched_chunk_and_keeps_an_edited_one() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let step = sources_step();
        show_next_hint(root, &step).unwrap();
        hide_last_hint(root, &step).unwrap();
        let text = fs::read_to_string(root.join("sources/sources.yaml")).unwrap();
        assert!(!text.contains("cds-hint:"));
        show_next_hint(root, &step).unwrap();
        let path = root.join("sources/sources.yaml");
        let mut edited = fs::read_to_string(&path).unwrap();
        edited = edited.replace("version: 2", "version: 9");
        fs::write(&path, edited).unwrap();
        let effect = hide_last_hint(root, &step).unwrap();
        assert!(matches!(effect, HintEffect::Edited(_)));
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("version: 9"));
    }

    #[test]
    fn show_hint_prepends_above_text_the_student_already_typed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let step = sources_step();
        let path = root.join("sources/sources.yaml");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "name: mine\n").unwrap();
        show_next_hint(root, &step).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let hint = text.find("# cds-hint: 1").unwrap();
        let mine = text.find("name: mine").unwrap();
        assert!(hint < mine);
        show_next_hint(root, &step).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let first = text.find("# cds-hint: 1").unwrap();
        let second = text.find("# cds-hint: 2").unwrap();
        let mine = text.find("name: mine").unwrap();
        assert!(first < second && second < mine);
        let before = text.clone();
        let effect = show_next_hint(root, &step).unwrap();
        assert!(matches!(effect, HintEffect::Complete(_)));
        assert_eq!(fs::read_to_string(&path).unwrap(), before);
    }

    #[test]
    fn progress_root_stays_inside_the_lesson() {
        let dir = tempfile::tempdir().unwrap();
        let lesson = dir.path();
        assert_eq!(progress_root(lesson, &LessonUi::default()), lesson);
        let nested = LessonUi {
            tutorial: true,
            root: "work".to_string(),
        };
        assert_eq!(progress_root(lesson, &nested), lesson.join("work"));
        let climbed = LessonUi {
            tutorial: false,
            root: "../outside".to_string(),
        };
        assert_eq!(progress_root(lesson, &climbed), lesson);
    }
}
