//! Guided git for one lesson. This is not a git repository.
//!
//! The branch, commits, and release live in `.cds/git.json` under the progress root.
//! Points and trophies live in the curriculum `.cds/profile.json`.
//! See [[docs/adr/0017-lesson-git-and-marts]].

use std::fs;
use std::path::Path;

use crate::error::IdeError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitCommit {
    pub pebble: String,
    pub message: String,
    pub pushed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitState {
    pub branch: String,
    pub feature: String,
    pub ritual: String,
    pub staged: bool,
    pub released: bool,
    pub commits: Vec<GitCommit>,
}

impl Default for GitState {
    fn default() -> Self {
        Self {
            branch: "dev".to_string(),
            feature: String::new(),
            ritual: String::new(),
            staged: false,
            released: false,
            commits: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PebbleGate {
    pub slug: String,
    pub title: String,
    pub passed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishTier {
    Dev,
    Prod,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitLine {
    pub kind: &'static str,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitOutcome {
    pub state: GitState,
    pub lines: Vec<GitLine>,
    pub publish: Option<PublishTier>,
    pub points: u32,
    pub trophy: Option<&'static str>,
    pub dirty: bool,
}

pub struct GitContext<'a> {
    pub lesson: u16,
    pub next_slug: Option<&'a str>,
    pub next_title: &'a str,
    pub release_ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub points: u32,
    pub trophies: Vec<String>,
    pub started: Vec<String>,
    pub streak: u32,
    pub last_day: String,
    pub last_night: String,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            points: 0,
            trophies: Vec::new(),
            started: Vec::new(),
            streak: 0,
            last_day: String::new(),
            last_night: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calendar {
    pub day: String,
    pub hour: u32,
}

/// Add points and a trophy. `cuby`, `first-branch`, `blame-cuby`, `konami`, and
/// `deleted-rows` pay their points once. Other trophies pay again.
pub fn grant(profile: &mut Profile, points: u32, trophy: Option<&str>) {
    let fresh = trophy.is_some_and(|id| !profile.trophies.iter().any(|item| item == id));
    let once = matches!(
        trophy,
        Some("cuby" | "first-branch" | "blame-cuby" | "konami" | "deleted-rows")
    );
    if let Some(id) = trophy
        && fresh
    {
        profile.trophies.push(id.to_string());
    }
    if points > 0 && !(once && !fresh) {
        profile.points += points;
    }
}

/// A pebble push on a new local day moves the streak. A late hour pays the night shift once per night.
pub fn apply_calendar(profile: &mut Profile, calendar: &Calendar, pushed: bool) {
    if pushed && valid_day(&calendar.day) && calendar.day != profile.last_day {
        if previous_day(&calendar.day).as_deref() == Some(profile.last_day.as_str()) {
            profile.streak = profile.streak.saturating_add(1);
        } else {
            profile.streak = 1;
        }
        profile.last_day = calendar.day.clone();
        if profile.streak == 2 {
            grant(profile, 10, Some("streak"));
        } else if profile.streak == 7 {
            grant(profile, 25, Some("week-streak"));
        } else if profile.streak > 2 {
            grant(profile, 5, None);
        }
    }
    if let Some(night) = night_key(&calendar.day, calendar.hour)
        && profile.last_night != night
    {
        profile.last_night = night;
        grant(profile, 10, Some("night-shift"));
    }
}

pub fn valid_day(day: &str) -> bool {
    parse_ymd(day).is_some()
}

fn night_key(day: &str, hour: u32) -> Option<String> {
    if !valid_day(day) || hour > 23 {
        return None;
    }
    if hour >= 22 {
        return Some(day.to_string());
    }
    if hour < 5 {
        return previous_day(day);
    }
    None
}

fn previous_day(day: &str) -> Option<String> {
    let (year, month, day_of_month) = parse_ymd(day)?;
    let (year, month, day_of_month) = if day_of_month > 1 {
        (year, month, day_of_month - 1)
    } else if month > 1 {
        (year, month - 1, days_in_month(year, month - 1))
    } else {
        (year - 1, 12, 31)
    };
    Some(format!("{year:04}-{month:02}-{day_of_month:02}"))
}

fn parse_ymd(day: &str) -> Option<(i32, u32, u32)> {
    let mut parts = day.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day_of_month: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || year < 1 {
        return None;
    }
    if day_of_month < 1 || day_of_month > days_in_month(year, month) {
        return None;
    }
    Some((year, month, day_of_month))
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
        2 => 28,
        _ => 0,
    }
}

pub fn load(root: &Path) -> GitState {
    let Ok(text) = fs::read_to_string(root.join(".cds/git.json")) else {
        return GitState::default();
    };
    parse_state(&text)
}

pub fn save(root: &Path, state: &GitState) -> Result<(), IdeError> {
    let dir = root.join(".cds");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("git.json"), render_state(state))?;
    Ok(())
}

pub fn feature_started(root: &Path) -> bool {
    !load(root).feature.is_empty()
}

pub fn load_profile(curriculum_dir: &Path) -> Option<Profile> {
    let text = fs::read_to_string(curriculum_dir.join(".cds/profile.json")).ok()?;
    Some(parse_profile(&text))
}

pub fn save_profile(curriculum_dir: &Path, profile: &Profile) -> Result<(), IdeError> {
    let dir = curriculum_dir.join(".cds");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("profile.json"), render_profile(profile))?;
    Ok(())
}

pub fn rank(points: u32) -> &'static str {
    match points {
        0..=29 => "New hire",
        30..=119 => "Analyst",
        120..=199 => "Modeler",
        _ => "Release captain",
    }
}

pub fn next_pebble<'a>(pebbles: &'a [PebbleGate], state: &GitState) -> Option<&'a PebbleGate> {
    for pebble in pebbles {
        let pushed = state
            .commits
            .iter()
            .any(|commit| commit.pebble == pebble.slug && commit.pushed);
        if pushed {
            continue;
        }
        if !pebble.passed {
            return None;
        }
        return Some(pebble);
    }
    None
}

pub fn release_ready(pebbles: &[PebbleGate], state: &GitState) -> bool {
    !state.released
        && !pebbles.is_empty()
        && pebbles.iter().all(|pebble| {
            pebble.passed
                && state
                    .commits
                    .iter()
                    .any(|commit| commit.pebble == pebble.slug && commit.pushed)
        })
}

pub fn hint(state: &GitState, ctx: &GitContext<'_>) -> String {
    if state.feature.is_empty() {
        return "git checkout -b feat/<name>".to_string();
    }
    if ctx.release_ready {
        return match state.ritual.as_str() {
            "rel-merge" => format!("git merge {}", state.feature),
            "rel-push" => "git push".to_string(),
            _ => "git checkout dev".to_string(),
        };
    }
    if state.branch != state.feature {
        return format!("git checkout {}", state.feature);
    }
    match state.ritual.as_str() {
        "add" => "git add -U".to_string(),
        "commit" => "git commit -m \"what this pebble does\"".to_string(),
        "push" => "git push".to_string(),
        _ => "git status".to_string(),
    }
}

pub fn apply_command(state: &GitState, command: &str, ctx: &GitContext<'_>) -> GitOutcome {
    let mut next = state.clone();
    let Some(tokens) = tokenize(command) else {
        return outcome(
            next,
            command,
            vec![err("That quote is unfinished.")],
            None,
            0,
            None,
            false,
        );
    };
    let words: Vec<&str> = tokens.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["git", "cuby"] => outcome(
            next,
            command,
            vec![
                out("Cuby waves. The cube on their chest clicks into place."),
                hint_line("Trophy: Cuby. Five points, once."),
            ],
            None,
            5,
            Some("cuby"),
            false,
        ),
        ["git", "blame", "cuby"] => outcome(
            next,
            command,
            vec![
                out("Cuby tilts the cube. The log says the last editor was Cuby."),
                hint_line("Trophy: Blame Cuby. Eight points, once."),
            ],
            None,
            8,
            Some("blame-cuby"),
            false,
        ),
        ["git", "status"] => status(&mut next, command, ctx),
        ["git", "add", "-U"] => add(&mut next, command, ctx),
        ["git", "checkout", "-b", name] => checkout_new(&mut next, command, name),
        ["git", "checkout", "dev"] => checkout_dev(&mut next, command, ctx),
        ["git", "checkout", name] => checkout_existing(&mut next, command, name),
        ["git", "commit", "-m", message] => commit(&mut next, command, message, ctx),
        ["git", "merge", name] => merge(&mut next, command, name),
        ["git", "push"] => push(&mut next, command, ctx),
        ["git", "add", ..] => outcome(
            next,
            command,
            vec![err("Use git add -U so every lesson change is staged.")],
            None,
            0,
            None,
            false,
        ),
        _ => outcome(
            next,
            command,
            vec![
                err("This terminal knows a small git."),
                hint_line(&format!("Next: {}", hint(state, ctx))),
            ],
            None,
            0,
            None,
            false,
        ),
    }
}

fn status(state: &mut GitState, command: &str, ctx: &GitContext<'_>) -> GitOutcome {
    let mut lines = vec![out(&format!("On branch {}", state.branch))];
    if state.feature.is_empty() {
        lines.push(out(
            "Lesson edits are on dev, which is where this lesson starts.",
        ));
    } else if ctx.release_ready && state.ritual.is_empty() {
        lines.push(out(
            "Every pebble is on the dev mart. The prod release is open.",
        ));
    } else if state.branch == state.feature {
        if let Some(slug) = ctx.next_slug {
            if state.ritual.is_empty() {
                state.ritual = "add".to_string();
            }
            lines.push(out(&format!(
                "Ready to commit: {} ({slug})",
                ctx.next_title
            )));
        } else if state.released {
            lines.push(out("This lesson is on the prod mart."));
        } else {
            lines.push(out(
                "Finish this pebble's steps. Then run git status again.",
            ));
        }
    }
    lines.push(hint_line(&format!("Next: {}", hint(state, ctx))));
    outcome(state.clone(), command, lines, None, 0, None, true)
}

fn add(state: &mut GitState, command: &str, ctx: &GitContext<'_>) -> GitOutcome {
    if state.feature.is_empty() || state.branch != state.feature {
        return outcome(
            state.clone(),
            command,
            vec![err(&format!(
                "You are on {}. {}",
                state.branch,
                hint(state, ctx)
            ))],
            None,
            0,
            None,
            false,
        );
    }
    if state.ritual != "add" {
        return outcome(
            state.clone(),
            command,
            vec![err(&format!(
                "Run the steps in order. Next: {}",
                hint(state, ctx)
            ))],
            None,
            0,
            None,
            false,
        );
    }
    if ctx.next_slug.is_none() {
        return outcome(
            state.clone(),
            command,
            vec![err("No pebble is ready to commit. Finish its steps first.")],
            None,
            0,
            None,
            false,
        );
    }
    state.staged = true;
    state.ritual = "commit".to_string();
    outcome(
        state.clone(),
        command,
        vec![
            out("Staged every change in the lesson."),
            hint_line("Next: git commit -m \"what this pebble does\""),
        ],
        None,
        0,
        None,
        true,
    )
}

fn checkout_new(state: &mut GitState, command: &str, name: &str) -> GitOutcome {
    if !state.feature.is_empty() {
        return outcome(
            state.clone(),
            command,
            vec![err(&format!(
                "You already have {}. git checkout {} returns to it.",
                state.feature, state.feature
            ))],
            None,
            0,
            None,
            false,
        );
    }
    if !valid_feature(name) {
        return outcome(
            state.clone(),
            command,
            vec![err(
                "Name the branch feat/<short-name>. Letters, digits, hyphen, and underscore.",
            )],
            None,
            0,
            None,
            false,
        );
    }
    state.feature = name.to_string();
    state.branch = name.to_string();
    state.ritual.clear();
    outcome(
        state.clone(),
        command,
        vec![
            out(&format!(
                "Switched to a new branch '{name}'. Your edits came with you."
            )),
            hint_line("Next: git status"),
        ],
        None,
        15,
        Some("first-branch"),
        true,
    )
}

fn checkout_dev(state: &mut GitState, command: &str, ctx: &GitContext<'_>) -> GitOutcome {
    if !ctx.release_ready {
        return outcome(
            state.clone(),
            command,
            vec![err(&format!(
                "Stay on {} until every pebble is pushed. Next: {}",
                if state.feature.is_empty() {
                    "a feature branch"
                } else {
                    state.feature.as_str()
                },
                hint(state, ctx)
            ))],
            None,
            0,
            None,
            false,
        );
    }
    if state.ritual == "push" {
        return outcome(
            state.clone(),
            command,
            vec![err("Push the pebble before you leave the feature branch.")],
            None,
            0,
            None,
            false,
        );
    }
    state.branch = "dev".to_string();
    state.ritual = "rel-merge".to_string();
    outcome(
        state.clone(),
        command,
        vec![
            out("Switched to branch dev."),
            hint_line(&format!("Next: git merge {}", state.feature)),
        ],
        None,
        0,
        None,
        true,
    )
}

fn checkout_existing(state: &mut GitState, command: &str, name: &str) -> GitOutcome {
    if name == state.feature && !state.feature.is_empty() {
        if state.ritual.starts_with("rel-") {
            return outcome(
                state.clone(),
                command,
                vec![err(
                    "Finish the prod release from dev, or keep going with git push.",
                )],
                None,
                0,
                None,
                false,
            );
        }
        state.branch = state.feature.clone();
        return outcome(
            state.clone(),
            command,
            vec![out(&format!("Switched to branch {name}."))],
            None,
            0,
            None,
            true,
        );
    }
    outcome(
        state.clone(),
        command,
        vec![err(
            "That branch is not the feature branch for this lesson. Use git checkout -b feat/<name> once, from dev.",
        )],
        None,
        0,
        None,
        false,
    )
}

fn commit(state: &mut GitState, command: &str, message: &str, ctx: &GitContext<'_>) -> GitOutcome {
    let message = message.trim();
    if message.is_empty() {
        return outcome(
            state.clone(),
            command,
            vec![err(
                "A commit needs a message. git commit -m \"describe the pebble\"",
            )],
            None,
            0,
            None,
            false,
        );
    }
    if state.ritual != "commit" || !state.staged {
        return outcome(
            state.clone(),
            command,
            vec![err(&format!(
                "Run the steps in order. Next: {}",
                hint(state, ctx)
            ))],
            None,
            0,
            None,
            false,
        );
    }
    let Some(slug) = ctx.next_slug else {
        return outcome(
            state.clone(),
            command,
            vec![err("No pebble is ready to commit.")],
            None,
            0,
            None,
            false,
        );
    };
    state.commits.push(GitCommit {
        pebble: slug.to_string(),
        message: message.to_string(),
        pushed: false,
    });
    state.staged = false;
    state.ritual = "push".to_string();
    outcome(
        state.clone(),
        command,
        vec![
            out(&format!("[{}] {message}", &state.feature)),
            hint_line("Next: git push"),
        ],
        None,
        0,
        None,
        true,
    )
}

fn merge(state: &mut GitState, command: &str, name: &str) -> GitOutcome {
    if state.ritual != "rel-merge" || state.branch != "dev" {
        return outcome(
            state.clone(),
            command,
            vec![err("The prod release starts with git checkout dev.")],
            None,
            0,
            None,
            false,
        );
    }
    if name != state.feature {
        return outcome(
            state.clone(),
            command,
            vec![err(&format!(
                "Merge your feature branch: git merge {}",
                state.feature
            ))],
            None,
            0,
            None,
            false,
        );
    }
    state.ritual = "rel-push".to_string();
    outcome(
        state.clone(),
        command,
        vec![
            out(&format!("Merged {name} into dev.")),
            hint_line("Next: git push"),
        ],
        None,
        0,
        None,
        true,
    )
}

fn push(state: &mut GitState, command: &str, ctx: &GitContext<'_>) -> GitOutcome {
    if state.ritual == "rel-push" {
        state.released = true;
        state.ritual.clear();
        let database = format!("hbl_lesson{:02}_prod_mart", ctx.lesson);
        return outcome(
            state.clone(),
            command,
            vec![out(&format!(
                "Merge request dev to prod accepted. {database} now has this lesson. Restart Snowflake so the tree reloads."
            ))],
            Some(PublishTier::Prod),
            100,
            Some("shipped"),
            true,
        );
    }
    if state.ritual != "push" {
        return outcome(
            state.clone(),
            command,
            vec![err(&format!(
                "Run the steps in order. Next: {}",
                hint(state, ctx)
            ))],
            None,
            0,
            None,
            false,
        );
    }
    let index = state.commits.iter().rposition(|commit| !commit.pushed);
    let Some(index) = index else {
        return outcome(
            state.clone(),
            command,
            vec![err("Nothing to push. Commit the pebble first.")],
            None,
            0,
            None,
            false,
        );
    };
    state.commits[index].pushed = true;
    state.ritual.clear();
    let database = format!("hbl_lesson{:02}_dev_mart", ctx.lesson);
    let first = state.commits.iter().filter(|commit| commit.pushed).count() == 1;
    outcome(
        state.clone(),
        command,
        vec![out(&format!(
            "Pushed to dev. {database} updated. Restart Snowflake so the tree reloads."
        ))],
        Some(PublishTier::Dev),
        25,
        first.then_some("first-push"),
        true,
    )
}

fn valid_feature(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("feat/") else {
        return false;
    };
    !rest.is_empty()
        && !rest.contains("..")
        && !rest.starts_with('/')
        && !rest.ends_with('/')
        && rest
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.')
}

fn outcome(
    state: GitState,
    command: &str,
    mut lines: Vec<GitLine>,
    publish: Option<PublishTier>,
    points: u32,
    trophy: Option<&'static str>,
    dirty: bool,
) -> GitOutcome {
    let mut all = vec![GitLine {
        kind: "cmd",
        text: format!("$ {}", command.trim()),
    }];
    all.append(&mut lines);
    GitOutcome {
        state,
        lines: all,
        publish,
        points,
        trophy,
        dirty,
    }
}

fn out(text: &str) -> GitLine {
    GitLine {
        kind: "out",
        text: text.to_string(),
    }
}

fn err(text: &str) -> GitLine {
    GitLine {
        kind: "err",
        text: text.to_string(),
    }
}

fn hint_line(text: &str) -> GitLine {
    GitLine {
        kind: "hint",
        text: text.to_string(),
    }
}

fn tokenize(input: &str) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    for ch in input.trim().chars() {
        if let Some(mark) = quote {
            if ch == mark {
                tokens.push(std::mem::take(&mut current));
                quote = None;
            } else {
                current.push(ch);
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            if !current.is_empty() {
                return None;
            }
            quote = Some(ch);
            continue;
        }
        if ch.is_whitespace() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            continue;
        }
        current.push(ch);
    }
    if quote.is_some() {
        return None;
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    Some(tokens)
}

fn render_state(state: &GitState) -> String {
    let mut commits = String::new();
    for (index, commit) in state.commits.iter().enumerate() {
        if index > 0 {
            commits.push_str(",\n");
        }
        commits.push_str(&format!(
            "    {{\"pebble\": \"{}\", \"message\": \"{}\", \"pushed\": {}}}",
            json_escape(&commit.pebble),
            json_escape(&commit.message),
            if commit.pushed { "true" } else { "false" }
        ));
    }
    format!(
        "{{\n  \"branch\": \"{}\",\n  \"feature\": \"{}\",\n  \"ritual\": \"{}\",\n  \"staged\": {},\n  \"released\": {},\n  \"commits\": [\n{commits}\n  ]\n}}\n",
        json_escape(&state.branch),
        json_escape(&state.feature),
        json_escape(&state.ritual),
        if state.staged { "true" } else { "false" },
        if state.released { "true" } else { "false" },
    )
}

fn parse_state(text: &str) -> GitState {
    let mut state = GitState {
        branch: string_field(text, "branch").unwrap_or_else(|| "dev".to_string()),
        feature: string_field(text, "feature").unwrap_or_default(),
        ritual: string_field(text, "ritual").unwrap_or_default(),
        staged: bool_field(text, "staged"),
        released: bool_field(text, "released"),
        commits: Vec::new(),
    };
    if state.branch.is_empty() {
        state.branch = "dev".to_string();
    }
    for object in text.split("{\"pebble\"").skip(1) {
        let body = format!("{{\"pebble\"{object}");
        let Some(pebble) = string_field(&body, "pebble") else {
            continue;
        };
        state.commits.push(GitCommit {
            pebble,
            message: string_field(&body, "message").unwrap_or_default(),
            pushed: bool_field(&body, "pushed"),
        });
    }
    state
}

fn render_profile(profile: &Profile) -> String {
    format!(
        "{{\n  \"points\": {},\n  \"trophies\": [{}],\n  \"started\": [{}],\n  \"streak\": {},\n  \"last_day\": \"{}\",\n  \"last_night\": \"{}\"\n}}\n",
        profile.points,
        quoted_list(&profile.trophies),
        quoted_list(&profile.started),
        profile.streak,
        json_escape(&profile.last_day),
        json_escape(&profile.last_night),
    )
}

fn parse_profile(text: &str) -> Profile {
    Profile {
        points: number_field(text, "points"),
        trophies: string_list(text, "trophies"),
        started: string_list(text, "started"),
        streak: number_field(text, "streak"),
        last_day: string_field(text, "last_day").unwrap_or_default(),
        last_night: string_field(text, "last_night").unwrap_or_default(),
    }
}

fn quoted_list(values: &[String]) -> String {
    values
        .iter()
        .map(|value| format!("\"{}\"", json_escape(value)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn string_field(text: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{key}\": \"");
    let start = text.find(&pattern)? + pattern.len();
    let rest = &text[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(escaped) = chars.next() {
                out.push(escaped);
            }
            continue;
        }
        if ch == '"' {
            return Some(out);
        }
        out.push(ch);
    }
    None
}

fn bool_field(text: &str, key: &str) -> bool {
    text.contains(&format!("\"{key}\": true"))
}

fn number_field(text: &str, key: &str) -> u32 {
    let pattern = format!("\"{key}\": ");
    let Some(start) = text.find(&pattern) else {
        return 0;
    };
    text[start + pattern.len()..]
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

fn string_list(text: &str, key: &str) -> Vec<String> {
    let pattern = format!("\"{key}\": [");
    let Some(start) = text.find(&pattern) else {
        return Vec::new();
    };
    let rest = &text[start + pattern.len()..];
    let Some(end) = rest.find(']') else {
        return Vec::new();
    };
    let mut values = Vec::new();
    let body = &rest[..end];
    let mut chars = body.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '"' {
            continue;
        }
        let mut value = String::new();
        while let Some(next) = chars.next() {
            if next == '\\' {
                if let Some(escaped) = chars.next() {
                    value.push(escaped);
                }
                continue;
            }
            if next == '"' {
                break;
            }
            value.push(next);
        }
        values.push(value);
    }
    values
}

fn json_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ")
        .replace('\r', " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx<'a>(slug: Option<&'a str>, release: bool) -> GitContext<'a> {
        GitContext {
            lesson: 1,
            next_slug: slug,
            next_title: "Employees",
            release_ready: release,
        }
    }

    fn run(state: &GitState, command: &str, slug: Option<&str>, release: bool) -> GitOutcome {
        apply_command(state, command, &ctx(slug, release))
    }

    #[test]
    fn feature_branch_then_commit_then_push() {
        let state = GitState::default();
        let created = run(&state, "git checkout -b feat/employees", None, false);
        assert_eq!(created.state.branch, "feat/employees");
        assert_eq!(created.points, 15);
        assert_eq!(created.trophy, Some("first-branch"));
        let status = run(&created.state, "git status", Some("01-employee"), false);
        assert_eq!(status.state.ritual, "add");
        let added = run(&status.state, "git add -U", Some("01-employee"), false);
        assert!(added.state.staged);
        let committed = run(
            &added.state,
            "git commit -m \"declare the workers\"",
            Some("01-employee"),
            false,
        );
        assert_eq!(committed.state.commits[0].message, "declare the workers");
        assert!(!committed.state.commits[0].pushed);
        let pushed = run(&committed.state, "git push", Some("01-employee"), false);
        assert!(pushed.state.commits[0].pushed);
        assert_eq!(pushed.publish, Some(PublishTier::Dev));
        assert_eq!(pushed.points, 25);
        assert!(
            pushed
                .lines
                .iter()
                .any(|line| line.text.contains("hbl_lesson01_dev_mart"))
        );
    }

    #[test]
    fn commands_out_of_order_keep_the_state() {
        let state = GitState {
            branch: "feat/employees".to_string(),
            feature: "feat/employees".to_string(),
            ..GitState::default()
        };
        let pushed = run(&state, "git push", Some("01-employee"), false);
        assert!(pushed.lines.iter().any(|line| line.kind == "err"));
        assert!(pushed.state.commits.is_empty());
        assert!(!pushed.dirty);
        let waiting = run(&state, "git status", None, false);
        assert!(
            waiting
                .lines
                .iter()
                .any(|line| line.text.contains("Finish this pebble"))
        );
        let named = run(
            &GitState::default(),
            "git checkout -b feature/nope",
            None,
            false,
        );
        assert!(named.state.feature.is_empty());
    }

    #[test]
    fn release_merges_dev_into_prod() {
        let state = GitState {
            branch: "feat/employees".to_string(),
            feature: "feat/employees".to_string(),
            commits: vec![GitCommit {
                pebble: "01-employee".to_string(),
                message: "workers".to_string(),
                pushed: true,
            }],
            ..GitState::default()
        };
        let dev = run(&state, "git checkout dev", None, true);
        assert_eq!(dev.state.branch, "dev");
        let merged = run(&dev.state, "git merge feat/employees", None, true);
        assert_eq!(merged.state.ritual, "rel-push");
        let shipped = run(&merged.state, "git push", None, true);
        assert!(shipped.state.released);
        assert_eq!(shipped.publish, Some(PublishTier::Prod));
        assert_eq!(shipped.trophy, Some("shipped"));
    }

    #[test]
    fn state_round_trip_keeps_the_commit() {
        let dir = tempfile::tempdir().unwrap();
        let state = GitState {
            branch: "feat/employees".to_string(),
            feature: "feat/employees".to_string(),
            ritual: "push".to_string(),
            staged: false,
            released: false,
            commits: vec![GitCommit {
                pebble: "01-employee".to_string(),
                message: "workers \"today\"".to_string(),
                pushed: false,
            }],
        };
        save(dir.path(), &state).unwrap();
        let loaded = load(dir.path());
        assert_eq!(loaded, state);
    }

    #[test]
    fn streak_grows_on_consecutive_days_and_night_shift_pays_once() {
        let mut profile = Profile::default();
        apply_calendar(
            &mut profile,
            &Calendar {
                day: "2026-11-28".to_string(),
                hour: 23,
            },
            true,
        );
        assert_eq!(profile.streak, 1);
        assert!(profile.trophies.contains(&"night-shift".to_string()));
        assert_eq!(profile.points, 10);
        apply_calendar(
            &mut profile,
            &Calendar {
                day: "2026-11-29".to_string(),
                hour: 1,
            },
            true,
        );
        assert_eq!(profile.streak, 2);
        assert!(profile.trophies.contains(&"streak".to_string()));
        assert_eq!(profile.points, 20);
        assert_eq!(profile.last_night, "2026-11-28");
        apply_calendar(
            &mut profile,
            &Calendar {
                day: "2026-12-01".to_string(),
                hour: 15,
            },
            true,
        );
        assert_eq!(profile.streak, 1);
        assert_eq!(previous_day("2026-03-01").as_deref(), Some("2026-02-28"));
        assert_eq!(previous_day("2024-03-01").as_deref(), Some("2024-02-29"));
        let dir = tempfile::tempdir().unwrap();
        save_profile(dir.path(), &profile).unwrap();
        assert_eq!(load_profile(dir.path()).unwrap(), profile);
    }

    #[test]
    fn git_blame_cuby_pays_once() {
        let once = run(&GitState::default(), "git blame cuby", None, false);
        assert_eq!(once.points, 8);
        assert_eq!(once.trophy, Some("blame-cuby"));
        assert!(!once.dirty);
    }
}
