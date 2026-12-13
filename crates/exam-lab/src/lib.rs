//! Adaptador de tabla de laboratorio sintética para probar el contrato VitalGraph.
//!
//! Los valores y rangos de este crate son fixtures de ingeniería. No representan
//! mediciones clínicas, no hacen predicciones y no deben usarse para decisiones de salud.

mod adapter;
mod error;
mod types;

pub use adapter::{features, locate, normalize, validate, LabAdapter};
pub use error::LabError;
pub use types::{LabFeature, LabRow, LabTable, NormalizedLabRow, SYNTHETIC_SOURCE_ID};

#[cfg(test)]
mod tests;
