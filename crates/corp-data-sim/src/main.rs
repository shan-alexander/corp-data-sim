//! Orchestrator binary. It binds each simulation to a localhost port.
//!
//! See [[docs/adr/0001-cargo-workspace-from-the-start]],
//! [[docs/adr/0007-axum-server-rendered-html]], and
//! [[docs/adr/0009-harborline-warehouse-layout]].

use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use cds_ide::{IdeConfig, block_on_serve as block_on_ide};
use cds_snowflake::block_on_serve;
use cds_world::{
    HarborlineProfile, PROD_MART_DATABASE, generate_harborline, publish_directory, reset_lesson,
};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("generate") => match parse_generate(args) {
            Ok(request) => run_generate(request),
            Err(message) => fail(message),
        },
        Some("ide") => match parse_ide(args) {
            Ok(request) => match block_on_ide(&request) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(1)
                }
            },
            Err(message) => fail(message),
        },
        Some("snowflake") => match parse_snowflake(args) {
            Ok(request) => match block_on_serve(&request.run, request.port) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(1)
                }
            },
            Err(message) => fail(message),
        },
        Some("lesson") => match parse_lesson(args) {
            Ok(request) => run_lesson(request),
            Err(message) => fail(message),
        },
        Some("project") => match parse_project(args) {
            Ok(request) => run_project(request),
            Err(message) => fail(message),
        },
        Some("--help") | Some("-h") | Some("help") => {
            usage();
            ExitCode::SUCCESS
        }
        Some(other) => fail(format!("unknown command '{other}'")),
        None => {
            println!("corp-data-sim orchestrator");
            println!("  ide                       open http://127.0.0.1:8106");
            println!("  generate                  write runs/harborline");
            println!("  snowflake                 open http://127.0.0.1:8101");
            println!(
                "  lesson reset N            empty hbl_lessonNN_dev_mart and hbl_lessonNN_prod_mart"
            );
            println!(
                "  project run               build curriculum/harborline/project into the prod mart"
            );
            ExitCode::SUCCESS
        }
    }
}

struct GenerateRequest {
    out: PathBuf,
    profile: HarborlineProfile,
}

struct SnowflakeRequest {
    run: PathBuf,
    port: u16,
}

struct LessonReset {
    run: PathBuf,
    lesson: u16,
}

struct ProjectRun {
    run: PathBuf,
    project: PathBuf,
}

fn run_generate(request: GenerateRequest) -> ExitCode {
    match generate_harborline(&request.profile, &request.out) {
        Ok(report) => {
            println!("wrote {}", request.out.display());
            let summary = &report.summary;
            println!(
                "  active customers {}  employees {}  debit {}  credit {}  unbalanced {}",
                summary.active_customers_end,
                summary.ending_employees,
                summary.journal_debit_cents,
                summary.journal_credit_cents,
                summary.unbalanced_entries
            );
            for table in &report.tables {
                println!("  {} ({} rows)", table.relative_path, table.rows);
            }
            if summary.journal_debit_cents != summary.journal_credit_cents
                || summary.unbalanced_entries > 0
                || summary.quota_errors > 0
                || summary.commission_errors > 0
                || summary.partner_fee_errors > 0
                || summary.payroll_errors > 0
                || summary.deferred_errors > 0
            {
                eprintln!("harborline tie-out failed; see meta/summary.json");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}

fn run_project(request: ProjectRun) -> ExitCode {
    let status = match Command::new("rbt")
        .arg("run")
        .arg("-p")
        .arg(&request.project)
        .arg("--format")
        .arg("parquet")
        .status()
    {
        Ok(status) => status,
        Err(error) => {
            eprintln!(
                "could not run rbt ({error}). Install it with: cargo install rbt-datalake --version 0.13.0"
            );
            return ExitCode::from(1);
        }
    };
    if !status.success() {
        eprintln!("rbt run failed");
        return ExitCode::from(1);
    }
    let stage = "mart/hbl_analytics_prod_mart/stage";
    let transform = "mart/hbl_analytics_prod_mart/transform";
    let mart = "mart/hbl_analytics_prod_mart/mart";
    match publish_directory(&request.run, PROD_MART_DATABASE, "stage", stage)
        .and_then(|_| publish_directory(&request.run, PROD_MART_DATABASE, "transform", transform))
        .and_then(|_| publish_directory(&request.run, PROD_MART_DATABASE, "mart", mart))
    {
        Ok(_) => {
            println!(
                "published {PROD_MART_DATABASE} from {}",
                request.project.display()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}

fn run_lesson(request: LessonReset) -> ExitCode {
    match reset_lesson(&request.run, request.lesson) {
        Ok(name) => {
            clear_lesson_git(request.lesson);
            println!("reset {name} in {}", request.run.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}

fn clear_lesson_git(lesson: u16) {
    let root = PathBuf::from("curriculum");
    let Ok(entries) = std::fs::read_dir(&root) else {
        return;
    };
    let folder = format!("{lesson:02}");
    for entry in entries.flatten() {
        let git = entry
            .path()
            .join("lessons")
            .join(&folder)
            .join(".cds/git.json");
        let _ = std::fs::remove_file(git);
    }
}

fn parse_generate(args: impl Iterator<Item = String>) -> Result<GenerateRequest, String> {
    let mut out = None;
    let mut seed = None;
    let mut divisor = None;
    let mut months = None;
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = Some(PathBuf::from(next_value(&mut args, "--out")?)),
            "--seed" => {
                seed = Some(parse_u64(&next_value(&mut args, "--seed")?, "--seed")?);
            }
            "--divisor" => {
                divisor = Some(parse_u32(
                    &next_value(&mut args, "--divisor")?,
                    "--divisor",
                )?);
            }
            "--months" => {
                months = Some(parse_u16(&next_value(&mut args, "--months")?, "--months")?);
            }
            other => return Err(format!("unknown flag '{other}'")),
        }
    }
    let mut profile = HarborlineProfile::default();
    if let Some(seed) = seed {
        profile.seed = seed;
    }
    if let Some(divisor) = divisor {
        profile.volume_divisor = divisor;
    }
    if let Some(months) = months {
        profile.months = months;
    }
    Ok(GenerateRequest {
        out: out.unwrap_or_else(|| PathBuf::from("runs/harborline")),
        profile,
    })
}

fn parse_ide(args: impl Iterator<Item = String>) -> Result<IdeConfig, String> {
    let mut port = 8106u16;
    let mut lesson = None;
    let mut run = PathBuf::from("runs/harborline");
    let mut curriculum = "harborline".to_string();
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => port = parse_u16(&next_value(&mut args, "--port")?, "--port")?,
            "--lesson" => {
                lesson = Some(parse_u16(&next_value(&mut args, "--lesson")?, "--lesson")?);
            }
            "--run" => run = PathBuf::from(next_value(&mut args, "--run")?),
            "--curriculum" => {
                curriculum = curriculum_name(&next_value(&mut args, "--curriculum")?)?;
            }
            other => return Err(format!("unknown flag '{other}'")),
        }
    }
    if port == 0 {
        return Err("--port must be from 1 through 65535".to_string());
    }
    if lesson == Some(0) {
        return Err("--lesson must be 1 or more".to_string());
    }
    let repo = env::current_dir().map_err(|error| error.to_string())?;
    let lessons_dir = repo.join("curriculum").join(&curriculum).join("lessons");
    Ok(IdeConfig {
        curriculum,
        lessons_dir,
        repo,
        port,
        lesson,
        run_dir: run.clone(),
        run_label: run.display().to_string(),
    })
}

fn curriculum_name(value: &str) -> Result<String, String> {
    let ok = !value.is_empty()
        && value
            .chars()
            .all(|item| item.is_ascii_alphanumeric() || item == '-' || item == '_');
    if ok {
        Ok(value.to_string())
    } else {
        Err(
            "--curriculum is one directory name, letters, digits, hyphen, or underscore."
                .to_string(),
        )
    }
}

fn parse_snowflake(args: impl Iterator<Item = String>) -> Result<SnowflakeRequest, String> {
    let mut run = PathBuf::from("runs/harborline");
    let mut port = 8101u16;
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--run" => run = PathBuf::from(next_value(&mut args, "--run")?),
            "--port" => port = parse_u16(&next_value(&mut args, "--port")?, "--port")?,
            other => return Err(format!("unknown flag '{other}'")),
        }
    }
    if port == 0 {
        return Err("--port must be from 1 through 65535".to_string());
    }
    Ok(SnowflakeRequest { run, port })
}

fn parse_lesson(args: impl Iterator<Item = String>) -> Result<LessonReset, String> {
    let mut args = args.peekable();
    match args.next().as_deref() {
        Some("reset") => {
            let lesson = parse_u16(
                &args
                    .next()
                    .ok_or_else(|| "lesson reset needs a number".to_string())?,
                "lesson",
            )?;
            let mut run = PathBuf::from("runs/harborline");
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--run" => run = PathBuf::from(next_value(&mut args, "--run")?),
                    other => return Err(format!("unknown flag '{other}'")),
                }
            }
            Ok(LessonReset { run, lesson })
        }
        Some(other) => Err(format!("unknown lesson command '{other}'")),
        None => Err("lesson needs a subcommand: reset".to_string()),
    }
}

fn parse_project(args: impl Iterator<Item = String>) -> Result<ProjectRun, String> {
    let mut args = args.peekable();
    match args.next().as_deref() {
        Some("run") => {
            let mut run = PathBuf::from("runs/harborline");
            let mut project = PathBuf::from("curriculum/harborline/project");
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--run" => run = PathBuf::from(next_value(&mut args, "--run")?),
                    "--project" => project = PathBuf::from(next_value(&mut args, "--project")?),
                    other => return Err(format!("unknown flag '{other}'")),
                }
            }
            Ok(ProjectRun { run, project })
        }
        Some(other) => Err(format!("unknown project command '{other}'")),
        None => Err("project needs a subcommand: run".to_string()),
    }
}

fn parse_u16(value: &str, flag: &str) -> Result<u16, String> {
    value
        .parse()
        .map_err(|_| format!("{flag} must be an integer"))
}

fn parse_u32(value: &str, flag: &str) -> Result<u32, String> {
    value
        .parse()
        .map_err(|_| format!("{flag} must be an integer"))
}

fn parse_u64(value: &str, flag: &str) -> Result<u64, String> {
    value
        .parse()
        .map_err(|_| format!("{flag} must be an integer"))
}

fn next_value(
    args: &mut std::iter::Peekable<impl Iterator<Item = String>>,
    flag: &str,
) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{flag} needs a value"))
}

fn fail(message: impl AsRef<str>) -> ExitCode {
    eprintln!("{}", message.as_ref());
    usage();
    ExitCode::from(2)
}

fn usage() {
    eprintln!(
        "\
Usage:
  corp-data-sim ide [--lesson N] [--port N] [--run DIR] [--curriculum NAME]
  corp-data-sim generate [--out DIR] [--seed N] [--divisor N] [--months N]
  corp-data-sim snowflake [--run DIR] [--port N]
  corp-data-sim lesson reset N [--run DIR]
  corp-data-sim project run [--run DIR] [--project DIR]

ide serves the Developer IDE. The default port is 8106.
generate writes the full Harborline company. The default directory is runs/harborline.
Divisor 1 and 48 months is the full company.
snowflake serves the catalog and a SQL worksheet. The default port is 8101.
lesson reset N empties hbl_lessonNN_dev_mart and hbl_lessonNN_prod_mart.
project run builds curriculum/harborline/project with rbt and registers the prod mart."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_generate_scales_the_full_company() {
        let request = parse_generate(
            [
                "--out",
                "runs/demo",
                "--seed",
                "3",
                "--divisor",
                "40",
                "--months",
                "2",
            ]
            .into_iter()
            .map(str::to_string),
        )
        .unwrap();
        assert_eq!(request.out, PathBuf::from("runs/demo"));
        assert_eq!(request.profile.seed, 3);
        assert_eq!(request.profile.volume_divisor, 40);
        assert_eq!(request.profile.months, 2);
    }

    #[test]
    fn parse_generate_defaults_to_runs_harborline() {
        let request = parse_generate(std::iter::empty()).unwrap();
        assert_eq!(request.out, PathBuf::from("runs/harborline"));
        assert_eq!(request.profile.months, 48);
        assert_eq!(request.profile.volume_divisor, 1);
    }

    #[test]
    fn parse_lesson_reset_targets_the_run() {
        let request = parse_lesson(
            ["reset", "13", "--run", "runs/class"]
                .into_iter()
                .map(str::to_string),
        )
        .unwrap();
        assert_eq!(request.lesson, 13);
        assert_eq!(request.run, PathBuf::from("runs/class"));
    }

    #[test]
    fn parse_ide_defaults_to_port_8106() {
        let request = parse_ide(std::iter::empty()).unwrap();
        assert_eq!(request.port, 8106);
        assert_eq!(request.lesson, None);
        assert!(
            request
                .lessons_dir
                .ends_with("curriculum/harborline/lessons")
        );
        let other = parse_ide(["--curriculum", "acme"].into_iter().map(str::to_string)).unwrap();
        assert!(other.lessons_dir.ends_with("curriculum/acme/lessons"));
        assert!(parse_ide(["--curriculum", "../other"].into_iter().map(str::to_string)).is_err());
    }

    #[test]
    fn parse_project_run_defaults_to_the_finished_project() {
        let request = parse_project(["run"].into_iter().map(str::to_string)).unwrap();
        assert_eq!(request.run, PathBuf::from("runs/harborline"));
        assert_eq!(
            request.project,
            PathBuf::from("curriculum/harborline/project")
        );
    }
}
