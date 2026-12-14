//! Ingesta determinista del PhysioNet/CinC Challenge 2017.
//!
//! Los scores y defaults provienen de `vitalgraph-exam-ecg` y son valores de
//! ingeniería, no valores clínicos. La ingesta nunca diagnostica ni trata.

mod audit;
mod catalog;
mod demo;
mod demo_support;
mod error;
mod extract;
mod mat;
mod output;
mod partition;
mod reference;
mod wfdb;

pub use audit::{audit, AuditOptions};
pub use catalog::{catalog, CatalogEntry, CatalogOptions, CatalogSummary, CATALOG_ATTRIBUTION};
pub use demo::{select_demo, DemoOptions, DemoRecordSummary, DemoSummary};
pub use error::IngestError;
pub use extract::{extract, Counts, ExtractOptions, Summary};
pub use mat::parse_mat_bytes;
pub use reference::{parse_reference_csv, RecordClass, ReferenceRecord};
pub use wfdb::{parse_header, read_record, Record, WfdbHeader};

#[cfg(test)]
mod tests;
