use serde::Serialize;
use vitalgraph_core::{
    AbstainReason, EvidenceItem, Exam, Observation, Prediction, Recommendation, Source,
};

use crate::DISCLAIMER;

#[derive(Debug, Clone, Serialize)]
pub struct ModelProvenance {
    pub provider: &'static str,
    pub training_job_arn: String,
    pub artifact_sha256: String,
}

#[derive(Debug, Serialize)]
pub struct CaseResponse {
    pub case_id: String,
    pub exam: Exam,
    pub signal: Vec<f32>,
    pub attribution: Option<String>,
    pub source_record: Option<String>,
    pub reference_class: Option<String>,
    pub observations: Vec<Observation>,
    pub prediction: Option<Prediction>,
    pub evidence: Vec<EvidenceItem>,
    pub sources: Vec<Source>,
    pub recommendation: Recommendation,
    pub abstain_reason: Option<AbstainReason>,
    pub narrative: String,
    /// `bedrock` o `template`: quién redactó `narrative`.
    pub narrative_source: &'static str,
    pub disclaimer: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_provenance: Option<ModelProvenance>,
    /// Contexto firmado para el copiloto; ausente si el copiloto no está habilitado.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analysis_token: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub disclaimer: &'static str,
    pub capabilities: Capabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_provenance: Option<ModelProvenance>,
}

#[derive(Debug, Serialize)]
pub struct Capabilities {
    pub chat: bool,
    /// `catalog`, `open` u `off`.
    pub upload: &'static str,
}

impl CaseResponse {
    /// `signal` es la señal del caso reservado (sintética o pública con licencia), no un dato de usuario.
    pub fn from_report(
        report: vitalgraph_evidence::EvidenceReport,
        signal: Vec<f32>,
        attribution: Option<String>,
        source_record: Option<String>,
        reference_class: Option<String>,
        narrative: (String, vitalgraph_evidence::NarrationOrigin),
    ) -> Self {
        Self {
            case_id: report.case_id,
            exam: report.exam,
            signal,
            attribution,
            source_record,
            reference_class,
            observations: report.observations,
            prediction: report.prediction,
            evidence: report.evidence,
            sources: report.sources,
            recommendation: report.recommendation,
            abstain_reason: report.abstain_reason,
            narrative: narrative.0,
            narrative_source: narrative.1.as_str(),
            disclaimer: DISCLAIMER,
            model_provenance: None,
            analysis_token: None,
        }
    }
}
