use std::path::Path;
use std::sync::Arc;

use datafusion::arrow::datatypes::DataType;
use datafusion::catalog::CatalogProvider;
use datafusion::catalog::memory::{MemoryCatalogProvider, MemorySchemaProvider};
use datafusion::common::TableReference;
use datafusion::prelude::{ParquetReadOptions, SessionConfig, SessionContext};

use cds_world::catalog::{Catalog, INGEST_DATABASE};

use crate::error::SnowflakeError;

/// Register every catalog table. The worksheet default is the Salesforce bronze schema.
pub async fn open_session(dir: &Path) -> Result<(SessionContext, Catalog), SnowflakeError> {
    let catalog = Catalog::load(dir)?;
    let config = SessionConfig::new()
        .with_default_catalog_and_schema(INGEST_DATABASE, "sfdc")
        .with_information_schema(true);
    let ctx = SessionContext::new_with_config(config);
    for database in &catalog.databases {
        let provider = MemoryCatalogProvider::new();
        for schema in &database.schemas {
            provider
                .register_schema(&schema.name, Arc::new(MemorySchemaProvider::new()))
                .map_err(|error| SnowflakeError::Message(error.to_string()))?;
        }
        ctx.register_catalog(database.name.clone(), Arc::new(provider));
    }
    for database in &catalog.databases {
        for schema in &database.schemas {
            for table in &schema.tables {
                let reference = TableReference::full(
                    database.name.clone(),
                    schema.name.clone(),
                    table.name.clone(),
                );
                let path = join_relative(dir, &table.path);
                let options = parquet_options(&schema.name, &table.name);
                ctx.register_parquet(reference, path.to_string_lossy().as_ref(), options)
                    .await?;
            }
        }
    }
    Ok((ctx, catalog))
}

fn parquet_options<'a>(schema: &str, table: &str) -> ParquetReadOptions<'a> {
    let options = ParquetReadOptions::default();
    if schema == "web" && table == "event" {
        options.table_partition_cols(vec![
            ("year".to_string(), DataType::Utf8),
            ("month".to_string(), DataType::Utf8),
        ])
    } else {
        options
    }
}

fn join_relative(dir: &Path, relative: &str) -> std::path::PathBuf {
    relative
        .split('/')
        .fold(dir.to_path_buf(), |path, part| path.join(part))
}
