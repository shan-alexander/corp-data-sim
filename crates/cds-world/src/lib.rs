//! Harborline source extracts and the warehouse catalog.
//!
//! See [[docs/adr/0003-one-company-with-source-shaped-extracts]],
//! [[docs/adr/0008-harborline-source-model]], and
//! [[docs/adr/0009-harborline-warehouse-layout]].
//! The on-disk layout is [[docs/concepts/run-directory]].

mod calendar;
pub mod catalog;
mod error;
mod harborline;
mod report;

pub use catalog::{
    Catalog, MartTier, PROD_MART_DATABASE, lesson_database, publish_directory, publish_lesson_mart,
    reset_lesson,
};
pub use error::WriteError;
pub use harborline::{HarborlineProfile, HarborlineReport, HarborlineSummary, generate_harborline};
pub use report::WrittenTable;
