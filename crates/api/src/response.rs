use serde::Serialize;
use vitalgraph_core::{
    AbstainReason, EvidenceItem, Exam, Observation, Prediction, Recommendation, Source,
};

use crate::DISCLAIMER;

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
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub disclaimer: &'static str,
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
        }
    }
}
