use vitalgraph_exam_ecg::AnalysisConfig;

/// Parámetros del motor. Los defaults son de ingeniería para fixtures, no
/// umbrales clínicos ni valores de calibración.
#[derive(Clone, Debug)]
pub struct EvidenceConfig {
    pub analysis: AnalysisConfig,
    /// Si es `Some`, sobreescribe el umbral del artefacto. Con `None` se usa
    /// `ModelArtifact::decision_threshold` (el elegido en validación por `train`).
    /// Score no calibrado mayor o igual al umbral -> revisión.
    pub review_score_threshold: Option<f64>,
    /// Magnitud absoluta considerada cero al clasificar una contribución.
    pub contribution_tolerance: f64,
    pub method: String,
    pub method_version: String,
    pub provenance: String,
    pub channel: String,
}

impl Default for EvidenceConfig {
    fn default() -> Self {
        Self {
            analysis: AnalysisConfig::default(),
            review_score_threshold: None,
            contribution_tolerance: 1e-9,
            method: "logistic_regression_logit_contribution".into(),
            method_version: "v1".into(),
            provenance: "synthetic_fixture".into(),
            channel: "lead_i".into(),
        }
    }
}

impl EvidenceConfig {
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if self
            .review_score_threshold
            .is_some_and(|value| !value.is_finite() || !(0.0..=1.0).contains(&value))
        {
            return Err("review_score_threshold debe estar entre 0 y 1");
        }
        if !self.contribution_tolerance.is_finite() || self.contribution_tolerance < 0.0 {
            return Err("contribution_tolerance debe ser finita y no negativa");
        }
        if self.method.is_empty() || self.method_version.is_empty() {
            return Err("method y method_version no pueden estar vacíos");
        }
        if self.channel.is_empty() || self.provenance.is_empty() {
            return Err("channel y provenance no pueden estar vacíos");
        }
        Ok(())
    }
}
