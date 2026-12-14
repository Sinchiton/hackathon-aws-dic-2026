use vitalgraph_core::{
    validate_references, AbstainReason, Contribution, EvidenceItem, Exam, ModalityMetadata,
    Observation, Prediction, Quality, RecommendationAction, ScoreKind,
};
use vitalgraph_exam_ecg::{analyze, EcgAnalysis};
use vitalgraph_model::{ModelArtifact, Prediction as ModelPrediction};

use crate::catalog::source_catalog;
use crate::config::EvidenceConfig;
use crate::error::EvidenceError;
use crate::evidence_items::{
    contribution_evidence, evidence_ids, missing_feature_evidence, quality_evidence, recommendation,
};
use crate::observations::{build_observations, feature_values};

#[derive(Debug, Clone)]
pub struct EvidenceReport {
    pub case_id: String,
    pub exam: Exam,
    pub observations: Vec<Observation>,
    pub prediction: Option<Prediction>,
    pub evidence: Vec<EvidenceItem>,
    pub sources: Vec<vitalgraph_core::Source>,
    pub recommendation: vitalgraph_core::Recommendation,
    pub abstain_reason: Option<AbstainReason>,
    pub quality_score: f32,
    pub quality_reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct EvidenceEngine {
    pub config: EvidenceConfig,
}

struct ReportContext {
    case_id: String,
    exam: Exam,
    observations: Vec<Observation>,
    evidence: Vec<EvidenceItem>,
    sources: Vec<vitalgraph_core::Source>,
    analysis: EcgAnalysis,
}

impl EvidenceEngine {
    pub fn new(config: EvidenceConfig) -> Self {
        Self { config }
    }

    pub fn analyze(
        &self,
        signal: &[f32],
        fs_hz: f32,
        artifact: &ModelArtifact,
        case_id: impl Into<String>,
    ) -> Result<EvidenceReport, EvidenceError> {
        self.config
            .validate()
            .map_err(EvidenceError::InvalidConfiguration)?;
        let case_id = case_id.into();
        let analysis = analyze(signal, fs_hz, &self.config.analysis)?;
        let sources = source_catalog();
        let exam = exam(&case_id, fs_hz, &self.config);
        let observations = build_observations(&analysis, signal.len(), fs_hz, &self.config.channel);
        let mut evidence = vec![quality_evidence(
            &analysis,
            signal.len(),
            fs_hz,
            &self.config,
        )];

        if !analysis.quality.fit_for_analysis {
            let abstain_reason = if analysis.quality.insufficient_beats {
                AbstainReason::InsufficientBeats
            } else {
                AbstainReason::Noise
            };
            return self.finish(
                ReportContext {
                    case_id,
                    exam,
                    observations,
                    evidence,
                    sources,
                    analysis,
                },
                RecommendationAction::REACQUIRE_FOR_REVIEW,
                Some(abstain_reason),
                "La señal no pasó el gate de calidad; no se generó predicción.",
            );
        }

        let values = match feature_values(&analysis.features, &artifact.feature_order) {
            Ok(values) => values,
            Err(missing) => {
                evidence.push(missing_feature_evidence(
                    &missing,
                    &analysis,
                    fs_hz,
                    &self.config,
                ));
                return self.finish(
                    ReportContext {
                        case_id,
                        exam,
                        observations,
                        evidence,
                        sources,
                        analysis,
                    },
                    RecommendationAction::INDETERMINATE,
                    Some(AbstainReason::MissingVariables),
                    "Falta una variable requerida; no se generó predicción.",
                );
            }
        };

        let model_prediction = artifact.predict(&values)?;
        let prediction = adapt_prediction(&model_prediction, artifact, Quality::Good);
        evidence.extend(contribution_evidence(
            &model_prediction,
            &analysis,
            fs_hz,
            &self.config,
        ));
        let threshold = self
            .config
            .review_score_threshold
            .unwrap_or(artifact.decision_threshold);
        let action = if model_prediction.score >= threshold {
            RecommendationAction::REVIEW
        } else {
            RecommendationAction::ROUTINE_REVIEW
        };
        let recommendation =
            recommendation(action, evidence_ids(&evidence), "Requiere revisión humana.");
        validate_references(&evidence, &sources, &recommendation)?;
        Ok(EvidenceReport {
            case_id,
            exam,
            observations,
            prediction: Some(prediction),
            evidence,
            sources,
            recommendation,
            abstain_reason: None,
            quality_score: analysis.quality.score,
            quality_reason: analysis.quality.reason,
        })
    }

    fn finish(
        &self,
        context: ReportContext,
        action: RecommendationAction,
        abstain_reason: Option<AbstainReason>,
        reason: &str,
    ) -> Result<EvidenceReport, EvidenceError> {
        let recommendation = recommendation(action, evidence_ids(&context.evidence), reason);
        validate_references(&context.evidence, &context.sources, &recommendation)?;
        Ok(EvidenceReport {
            case_id: context.case_id,
            exam: context.exam,
            observations: context.observations,
            prediction: None,
            evidence: context.evidence,
            sources: context.sources,
            recommendation,
            abstain_reason,
            quality_score: context.analysis.quality.score,
            quality_reason: context.analysis.quality.reason,
        })
    }
}

fn exam(case_id: &str, fs_hz: f32, config: &EvidenceConfig) -> Exam {
    Exam {
        id: case_id.into(),
        kind: "ecg_rhythm_review".into(),
        provenance: config.provenance.clone(),
        schema_version: "v1".into(),
        payload_ref: format!("fixture://{case_id}"),
        modality: ModalityMetadata {
            name: "ECG".into(),
            leads: vec![config.channel.clone()],
            sampling_hz: fs_hz as f64,
        },
    }
}

fn adapt_prediction(
    source: &ModelPrediction,
    artifact: &ModelArtifact,
    quality: Quality,
) -> Prediction {
    Prediction {
        model_id: artifact.model_id.clone(),
        model_version: artifact.model_version.clone(),
        target: source.target.clone(),
        score: source.score,
        score_kind: ScoreKind::RawScore,
        quality,
        abstain_reason: None,
        features: artifact.feature_order.clone(),
        contributions: source
            .contributions
            .iter()
            .map(|item| Contribution {
                feature: item.feature.clone(),
                weight: item.weight,
                standardized_value: item.standardized_value,
                logit: item.logit_contribution,
            })
            .collect(),
    }
}
