//! Procesamiento determinista de ECG sin dependencias externas.
//!
//! Este crate solo mide propiedades de una señal. Sus defaults son valores de
//! ingeniería para fixtures y prototipos, no umbrales clínicos.

mod analysis;
mod config;
mod detector;
mod error;
mod integrity;
mod metrics;
mod quality;
mod types;
mod validation;

pub use analysis::analyze;
pub use config::{AnalysisConfig, DetectionConfig, FeatureConfig, QualityConfig, ValidationConfig};
pub use detector::{detect_r_peaks, detect_r_peaks_with_config};
pub use error::SignalError;
pub use integrity::IntegrityMetrics;
pub use metrics::{calculate_features, calculate_rr_intervals};
pub use quality::assess_quality;
pub use types::{EcgAnalysis, EcgFeatures, QualityReport, RrInterval};
pub use validation::{validate_signal, validate_signal_with_config};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_robustness;
