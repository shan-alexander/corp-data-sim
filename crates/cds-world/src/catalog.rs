//! Logical warehouse names for a Harborline run.
//!
//! See [[docs/adr/0009-harborline-warehouse-layout]].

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

pub fn lesson_database(lesson: u16) -> String {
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

/// Drop lesson `NN` back to empty schemas and an empty `lessons/NN/` directory.
pub fn reset_lesson(dir: &Path, lesson: u16) -> Result<String, WriteError> {
    if lesson == 0 || lesson > 99 {
        return Err(WriteError::Message(
            "lesson number must be from 1 through 99".to_string(),
        ));
    }
    let name = lesson_database(lesson);
    let mut catalog = Catalog::load(dir)?;
    catalog.databases.retain(|database| database.name != name);
    catalog.databases.push(empty_mart(&name));
    let lesson_dir = dir.join("lessons").join(format!("{lesson:02}"));
    if lesson_dir.exists() {
        fs::remove_dir_all(&lesson_dir)?;
    }
    fs::create_dir_all(&lesson_dir)?;
    catalog.write(dir)?;
    Ok(name)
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
        assert_eq!(name, "hbl_lesson_prod_mart_03");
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
            .filter(|database| database.name == name)
            .collect();
        assert_eq!(lessons.len(), 1);
        assert!(
            lessons[0]
                .schemas
                .iter()
                .all(|schema| schema.tables.is_empty())
        );
        assert!(reset_lesson(dir.path(), 0).is_err());
    }
}
