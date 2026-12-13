//! Entrenamiento local reproducible de una regresión logística binaria.
//!
//! El crate no llama a AWS ni descarga datos. El score del artefacto es un
//! score de ingeniería no calibrado; no representa una probabilidad clínica.

mod class_metrics;
mod classes;
mod csv;
mod data;
mod error;
mod metrics;
mod metrics_math;
mod quality_eval;
mod split;
mod synthetic;
mod trainer;

pub use classes::{ClassDataset, ClassRecord};
pub use data::{CsvDataset, Normalization, Sample};
pub use error::TrainError;
pub use metrics::{
    ClassMetrics, ClassWeighting, ClassificationMetrics, ConfusionMatrix, LabelAssistedEvaluation,
    MetricsReport, SetMetrics, ThresholdMetrics, TRAINING_DISCLAIMER,
};
pub use quality_eval::{QualityGateClassMetrics, QualityGateEvaluation, QualityGateTestMetrics};
pub use split::{split_by_group, DatasetSplit, SplitIndices};
pub use synthetic::{generate_synthetic_csv, SyntheticConfig};
pub use trainer::{train, TrainConfig, TrainedModel};

#[cfg(test)]
mod tests;
