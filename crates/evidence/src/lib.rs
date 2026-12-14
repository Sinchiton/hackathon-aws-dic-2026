//! Motor local de evidencia ECG: exam-ecg -> model -> contratos de core.

mod catalog;
mod config;
mod error;
mod evidence_items;
mod narrator;
mod observations;
mod pipeline;

pub use catalog::{source_catalog, REVIEW_DOI_VERIFIED, SOURCE_ID};
pub use config::EvidenceConfig;
pub use error::EvidenceError;
pub use narrator::{NarrationOrigin, Narrator, TemplateNarrator};
pub use pipeline::{EvidenceEngine, EvidenceReport};

#[cfg(test)]
mod tests;
