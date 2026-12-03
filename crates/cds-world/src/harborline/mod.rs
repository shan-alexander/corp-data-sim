//! Harborline's source extracts.
//!
//! See [[docs/adr/0008-harborline-source-model]], [[docs/adr/0009-harborline-warehouse-layout]],
//! [[docs/adr/0010-contacts-carry-commercial-status]], [[docs/adr/0011-accounts-keep-history]],
//! and [[docs/adr/0012-opportunities-quote-products]].

mod sim;
mod sink;

pub use sim::{HarborlineProfile, HarborlineReport, HarborlineSummary, generate_harborline};
