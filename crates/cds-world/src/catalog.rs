//! Logical warehouse names for a Harborline run.
//!
//! See [[docs/adr/0009-harborline-warehouse-layout]].
//! See [[docs/adr/0017-lesson-git-and-marts]].

use std::fs::{self, File};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::WriteError;

pub const INGEST_DATABASE: &str = "hbl_analytics_prod_ingest";
pub const DEV_MART_DATABASE: &str = "hbl_analytics_dev_mart";
pub const PROD_MART_DATABASE: &str = "hbl_analytics_prod_mart";

pub const MART_SCHEMAS: [&str; 5] = ["stage", "transform", "mart", "viz", "report"];

pub const STAGE_PREFIX: &str = "stg_";
pub const TRANSFORM_PREFIX: &str = "tf_";
pub const DIMENSION_PREFIX: &str = "dim_";
pub const FACT_PREFIX: &str = "fct_";
pub const OBT_PREFIX: &str = "obt_";
pub const REPORT_PREFIX: &str = "rpt_";

const CATALOG_JSON: &str = "catalog.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub databases: Vec<Database>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Database {
    pub name: String,
    pub schemas: Vec<Schema>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schema {
    pub name: String,
    pub tables: Vec<Table>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub path: String,
}

impl Catalog {
    pub fn load(dir: &Path) -> Result<Self, WriteError> {
        let file = File::open(dir.join(CATALOG_JSON))?;
        Ok(serde_json::from_reader(file)?)
    }

    pub fn write(&self, dir: &Path) -> Result<(), WriteError> {
        let file = File::create(dir.join(CATALOG_JSON))?;
        serde_json::to_writer_pretty(file, self)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MartTier {
    Dev,
    Prod,
}

impl MartTier {
    pub fn as_str(self) -> &'static str {
        match self {
            MartTier::Dev => "dev",
            MartTier::Prod => "prod",
        }
    }
}

/// `hbl_lesson01_dev_mart` or `hbl_lesson01_prod_mart`.
pub fn lesson_database(lesson: u16, tier: MartTier) -> String {
    format!("hbl_lesson{lesson:02}_{}_mart", tier.as_str())
}

fn legacy_lesson_database(lesson: u16) -> String {
    format!("hbl_lesson_prod_mart_{lesson:02}")
}

pub fn harborline_catalog() -> Catalog {
    Catalog {
        databases: vec![
            Database {
                name: INGEST_DATABASE.to_string(),
                schemas: vec![
                    schema(
                        "sfdc",
                        &[
                            ("account", "raw/salesforce/account.parquet"),
                            ("contact", "raw/salesforce/contact.parquet"),
                            ("user", "raw/salesforce/user.parquet"),
                            ("campaign", "raw/salesforce/campaign.parquet"),
                            ("inquiry", "raw/salesforce/inquiry.parquet"),
                            ("opportunity", "raw/salesforce/opportunity.parquet"),
                            (
                                "opportunity_history",
                                "raw/salesforce/opportunity_history.parquet",
                            ),
                            (
                                "opportunity_line",
                                "raw/salesforce/opportunity_line.parquet",
                            ),
                            ("booking", "raw/salesforce/booking.parquet"),
                            ("quota_credit", "raw/salesforce/quota_credit.parquet"),
                            (
                                "commission_earning",
                                "raw/salesforce/commission_earning.parquet",
                            ),
                            ("contract", "raw/salesforce/contract.parquet"),
                            ("subscription", "raw/salesforce/subscription.parquet"),
                            ("product", "raw/salesforce/product.parquet"),
                            ("case", "raw/salesforce/case.parquet"),
                        ],
                    ),
                    schema(
                        "netsuite",
                        &[
                            ("customer", "raw/netsuite/customer.parquet"),
                            ("item", "raw/netsuite/item.parquet"),
                            ("invoice", "raw/netsuite/invoice.parquet"),
                            ("invoice_line", "raw/netsuite/invoice_line.parquet"),
                            ("payment", "raw/netsuite/payment.parquet"),
                            ("credit_memo", "raw/netsuite/credit_memo.parquet"),
                            ("vendor", "raw/netsuite/vendor.parquet"),
                            ("vendor_bill", "raw/netsuite/vendor_bill.parquet"),
                            ("vendor_bill_line", "raw/netsuite/vendor_bill_line.parquet"),
                            ("gl_account", "raw/netsuite/gl_account.parquet"),
                            ("journal_entry", "raw/netsuite/journal_entry.parquet"),
                            ("journal_line", "raw/netsuite/journal_line.parquet"),
                        ],
                    ),
                    schema(
                        "workday",
                        &[
                            ("worker", "raw/workday/worker.parquet"),
                            ("payslip", "raw/workday/payslip.parquet"),
                        ],
                    ),
                    schema("web", &[("event", "raw/web/event")]),
                ],
            },
            empty_mart(DEV_MART_DATABASE),
            empty_mart(PROD_MART_DATABASE),
        ],
    }
}

pub fn write_harborline_catalog(dir: &Path) -> Result<(), WriteError> {
    harborline_catalog().write(dir)
}

/// Replace one schema's table list with the Parquet files in `relative_dir`.
///
/// `rbt` writes `model_name.parquet`. The catalog path stays relative to the run
/// directory and uses `/` separators. Files that are not `.parquet` are skipped.
pub fn publish_directory(
    dir: &Path,
    database: &str,
    schema_name: &str,
    relative_dir: &str,
) -> Result<Vec<String>, WriteError> {
    let absolute = relative_dir
        .split('/')
        .filter(|part| !part.is_empty())
        .fold(dir.to_path_buf(), |path, part| path.join(part));
    if !absolute.is_dir() {
        return Err(WriteError::Message(format!(
            "nothing to publish at {}",
            absolute.display()
        )));
    }
    let mut entries = fs::read_dir(&absolute)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    let mut tables = Vec::new();
    for entry in entries {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("parquet") {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        tables.push(Table {
            name: name.to_string(),
            path: format!("{relative_dir}/{name}.parquet"),
        });
    }
    if tables.is_empty() {
        return Err(WriteError::Message(format!(
            "no parquet tables in {}",
            absolute.display()
        )));
    }
    let names: Vec<String> = tables.iter().map(|table| table.name.clone()).collect();
    let mut catalog = Catalog::load(dir)?;
    let Some(database) = catalog
        .databases
        .iter_mut()
        .find(|item| item.name == database)
    else {
        return Err(WriteError::Message(format!(
            "catalog has no database {database}"
        )));
    };
    let Some(schema) = database
        .schemas
        .iter_mut()
        .find(|item| item.name == schema_name)
    else {
        return Err(WriteError::Message(format!(
            "catalog database has no schema {schema_name}"
        )));
    };
    schema.tables = tables;
    catalog.write(dir)?;
    Ok(names)
}

/// Copy a lesson's Parquet into `hbl_lessonNN_dev_mart` or `hbl_lessonNN_prod_mart`.
///
/// Dev publishes the working build under `lessons/NN/{stage,transform,mart}`.
/// Prod publishes the dev snapshot, so a later Run does not change prod.
pub fn publish_lesson_mart(dir: &Path, lesson: u16, tier: MartTier) -> Result<String, WriteError> {
    let name = ensure_lesson_database(dir, lesson, tier)?;
    let source_root = match tier {
        MartTier::Dev => format!("lessons/{lesson:02}"),
        MartTier::Prod => format!("lessons/{lesson:02}/dev"),
    };
    let mut any = false;
    for layer in ["stage", "transform", "mart"] {
        let source = format!("{source_root}/{layer}");
        let dest = format!("lessons/{lesson:02}/{}/{layer}", tier.as_str());
        if copy_parquet_layer(dir, &source, &dest)? {
            publish_directory(dir, &name, layer, &dest)?;
            any = true;
        } else {
            clear_schema(dir, &name, layer)?;
        }
    }
    if !any {
        return Err(WriteError::Message(format!(
            "Run rbt before you push. {name} publishes the Parquet from this lesson."
        )));
    }
    Ok(name)
}

fn ensure_lesson_database(dir: &Path, lesson: u16, tier: MartTier) -> Result<String, WriteError> {
    if lesson == 0 || lesson > 99 {
        return Err(WriteError::Message(
            "lesson number must be from 1 through 99".to_string(),
        ));
    }
    let name = lesson_database(lesson, tier);
    let mut catalog = Catalog::load(dir)?;
    if !catalog
        .databases
        .iter()
        .any(|database| database.name == name)
    {
        catalog.databases.push(empty_mart(&name));
        catalog.write(dir)?;
    }
    Ok(name)
}

fn clear_schema(dir: &Path, database_name: &str, schema_name: &str) -> Result<(), WriteError> {
    let mut catalog = Catalog::load(dir)?;
    let Some(database) = catalog
        .databases
        .iter_mut()
        .find(|item| item.name == database_name)
    else {
        return Ok(());
    };
    if let Some(schema) = database
        .schemas
        .iter_mut()
        .find(|item| item.name == schema_name)
    {
        schema.tables.clear();
    }
    catalog.write(dir)?;
    Ok(())
}

fn copy_parquet_layer(dir: &Path, source_rel: &str, dest_rel: &str) -> Result<bool, WriteError> {
    let source = relative_dir(dir, source_rel);
    let dest = relative_dir(dir, dest_rel);
    if dest.is_dir() {
        for entry in fs::read_dir(&dest)? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("parquet") {
                fs::remove_file(path)?;
            }
        }
    }
    if !source.is_dir() {
        return Ok(false);
    }
    let mut copied = false;
    let mut entries = fs::read_dir(&source)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("parquet") {
            continue;
        }
        fs::create_dir_all(&dest)?;
        let Some(name) = path.file_name() else {
            continue;
        };
        fs::copy(&path, dest.join(name))?;
        copied = true;
    }
    Ok(copied)
}

fn relative_dir(dir: &Path, relative: &str) -> std::path::PathBuf {
    relative
        .split('/')
        .filter(|part| !part.is_empty())
        .fold(dir.to_path_buf(), |path, part| path.join(part))
}

/// Drop lesson `NN` back to empty dev and prod schemas and an empty `lessons/NN/` directory.
pub fn reset_lesson(dir: &Path, lesson: u16) -> Result<String, WriteError> {
    if lesson == 0 || lesson > 99 {
        return Err(WriteError::Message(
            "lesson number must be from 1 through 99".to_string(),
        ));
    }
    let dev = lesson_database(lesson, MartTier::Dev);
    let prod = lesson_database(lesson, MartTier::Prod);
    let legacy = legacy_lesson_database(lesson);
    let mut catalog = Catalog::load(dir)?;
    catalog.databases.retain(|database| {
        database.name != dev && database.name != prod && database.name != legacy
    });
    catalog.databases.push(empty_mart(&dev));
    catalog.databases.push(empty_mart(&prod));
    let lesson_dir = dir.join("lessons").join(format!("{lesson:02}"));
    if lesson_dir.exists() {
        fs::remove_dir_all(&lesson_dir)?;
    }
    fs::create_dir_all(&lesson_dir)?;
    catalog.write(dir)?;
    Ok(format!("{dev} and {prod}"))
}

fn empty_mart(name: &str) -> Database {
    Database {
        name: name.to_string(),
        schemas: MART_SCHEMAS
            .into_iter()
            .map(|name| Schema {
                name: name.to_string(),
                tables: Vec::new(),
            })
            .collect(),
    }
}

fn schema(name: &str, tables: &[(&str, &str)]) -> Schema {
    Schema {
        name: name.to_string(),
        tables: tables
            .iter()
            .map(|(name, path)| Table {
                name: (*name).to_string(),
                path: (*path).to_string(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harborline_catalog_uses_the_warehouse_names() {
        let catalog = harborline_catalog();
        let names: Vec<_> = catalog
            .databases
            .iter()
            .map(|database| database.name.as_str())
            .collect();
        assert_eq!(
            names,
            vec![INGEST_DATABASE, DEV_MART_DATABASE, PROD_MART_DATABASE]
        );
        let ingest = &catalog.databases[0];
        assert_eq!(
            ingest
                .schemas
                .iter()
                .map(|schema| schema.name.as_str())
                .collect::<Vec<_>>(),
            vec!["sfdc", "netsuite", "workday", "web"]
        );
        let sfdc_tables: Vec<_> = ingest.schemas[0]
            .tables
            .iter()
            .map(|table| table.name.as_str())
            .collect();
        assert!(sfdc_tables.contains(&"opportunity"));
        assert!(sfdc_tables.contains(&"opportunity_line"));
        assert!(sfdc_tables.contains(&"user"));
        assert!(!sfdc_tables.contains(&"lead"));
        assert!(!sfdc_tables.contains(&"distribution"));
        assert_eq!(
            catalog.databases[2]
                .schemas
                .iter()
                .map(|schema| schema.name.as_str())
                .collect::<Vec<_>>(),
            MART_SCHEMAS.to_vec()
        );
        assert!(
            catalog.databases[2]
                .schemas
                .iter()
                .all(|schema| schema.tables.is_empty())
        );
    }

    #[test]
    fn lesson_reset_restores_an_empty_database() {
        let dir = tempfile::tempdir().unwrap();
        write_harborline_catalog(dir.path()).unwrap();
        let name = reset_lesson(dir.path(), 3).unwrap();
        assert_eq!(name, "hbl_lesson03_dev_mart and hbl_lesson03_prod_mart");
        let lesson_dir = dir.path().join("lessons").join("03");
        fs::write(lesson_dir.join("scratch.txt"), b"student").unwrap();
        reset_lesson(dir.path(), 3).unwrap();
        assert!(!lesson_dir.join("scratch.txt").exists());
        assert!(lesson_dir.is_dir());
        let published = dir
            .path()
            .join("mart")
            .join("hbl_analytics_prod_mart")
            .join("mart");
        fs::create_dir_all(&published).unwrap();
        fs::write(published.join("dim_account.parquet"), b"not-read").unwrap();
        fs::write(published.join("notes.txt"), b"skip").unwrap();
        let names = publish_directory(
            dir.path(),
            PROD_MART_DATABASE,
            "mart",
            "mart/hbl_analytics_prod_mart/mart",
        )
        .unwrap();
        assert_eq!(names, vec!["dim_account".to_string()]);
        let catalog = Catalog::load(dir.path()).unwrap();
        let mart = catalog
            .databases
            .iter()
            .find(|database| database.name == PROD_MART_DATABASE)
            .unwrap();
        let schema = mart
            .schemas
            .iter()
            .find(|schema| schema.name == "mart")
            .unwrap();
        assert_eq!(schema.tables.len(), 1);
        assert_eq!(schema.tables[0].name, "dim_account");
        assert_eq!(
            schema.tables[0].path,
            "mart/hbl_analytics_prod_mart/mart/dim_account.parquet"
        );
        let catalog = Catalog::load(dir.path()).unwrap();
        let lessons: Vec<_> = catalog
            .databases
            .iter()
            .filter(|database| database.name.starts_with("hbl_lesson03_"))
            .collect();
        assert_eq!(lessons.len(), 2);
        assert!(lessons.iter().all(|database| {
            database
                .schemas
                .iter()
                .all(|schema| schema.tables.is_empty())
        }));
        assert!(reset_lesson(dir.path(), 0).is_err());
    }

    #[test]
    fn publish_lesson_mart_copies_dev_then_prod() {
        let dir = tempfile::tempdir().unwrap();
        write_harborline_catalog(dir.path()).unwrap();
        let mart = dir.path().join("lessons/01/mart");
        fs::create_dir_all(&mart).unwrap();
        fs::write(mart.join("dim_employee.parquet"), b"rows").unwrap();
        let dev = publish_lesson_mart(dir.path(), 1, MartTier::Dev).unwrap();
        assert_eq!(dev, "hbl_lesson01_dev_mart");
        assert!(
            dir.path()
                .join("lessons/01/dev/mart/dim_employee.parquet")
                .is_file()
        );
        let prod = publish_lesson_mart(dir.path(), 1, MartTier::Prod).unwrap();
        assert_eq!(prod, "hbl_lesson01_prod_mart");
        let catalog = Catalog::load(dir.path()).unwrap();
        let prod_db = catalog
            .databases
            .iter()
            .find(|database| database.name == prod)
            .unwrap();
        let schema = prod_db
            .schemas
            .iter()
            .find(|schema| schema.name == "mart")
            .unwrap();
        assert_eq!(
            schema.tables[0].path,
            "lessons/01/prod/mart/dim_employee.parquet"
        );
        fs::write(mart.join("dim_employee.parquet"), b"edited").unwrap();
        let prod_bytes =
            fs::read(dir.path().join("lessons/01/prod/mart/dim_employee.parquet")).unwrap();
        assert_eq!(prod_bytes, b"rows");
    }
}
