use vitalgraph_core::{
    Contribution, Direction, EvidenceItem, EvidenceScope, Locator, Recommendation,
    RecommendationAction,
};
use vitalgraph_exam_ecg::EcgAnalysis;
use vitalgraph_model::Prediction as ModelPrediction;

use crate::catalog::SOURCE_ID;
use crate::config::EvidenceConfig;
use crate::observations::feature_locator;

const CAVEAT: &str = "No detectado no equivale a sano.";
const LIMITATIONS: [&str; 3] = [
    "Una sola derivación; no se afirma ausencia de onda P porque no fue medida.",
    "Sin validación clínica.",
    "El score es no calibrado y las contribuciones no son causalidad.",
];

pub(crate) fn quality_evidence(
    analysis: &EcgAnalysis,
    signal_len: usize,
    fs_hz: f32,
    config: &EvidenceConfig,
) -> EvidenceItem {
    EvidenceItem {
        id: "ev-quality".into(),
        scope: Some(EvidenceScope::Quality),
        observation_id: Some("obs-quality".into()),
        locator: Some(Locator::Signal {
            channel: config.channel.clone(),
            start_sample: 0,
            end_sample: signal_len.saturating_sub(1),
            sampling_hz: fs_hz as f64,
        }),
        claim: analysis.quality.reason.clone(),
        direction: Direction::Uncertain,
        contribution: None,
        method: "quality_gate/v1".into(),
        source_ids: vec![SOURCE_ID.into()],
        limitations: limitations(),
    }
}

pub(crate) fn contribution_evidence(
    prediction: &ModelPrediction,
    analysis: &EcgAnalysis,
    fs_hz: f32,
    config: &EvidenceConfig,
) -> Vec<EvidenceItem> {
    prediction
        .contributions
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let direction = if item.logit_contribution > config.contribution_tolerance {
                Direction::Support
            } else if item.logit_contribution < -config.contribution_tolerance {
                Direction::Against
            } else {
                Direction::Uncertain
            };
            EvidenceItem {
                id: format!("ev-feature-{}", index),
                scope: Some(EvidenceScope::Predictive),
                observation_id: Some(format!("obs-feature-{}", feature_index(&item.feature))),
                locator: Some(feature_locator(analysis, fs_hz, &config.channel)),
                claim: format!(
                    "La feature '{}' aportó al logit no calibrado.",
                    item.feature
                ),
                direction,
                contribution: Some(Contribution {
                    feature: item.feature.clone(),
                    weight: item.weight,
                    standardized_value: item.standardized_value,
                    logit: item.logit_contribution,
                }),
                method: format!("{}/{}", config.method, config.method_version),
                source_ids: vec![SOURCE_ID.into()],
                limitations: limitations(),
            }
        })
        .collect()
}

pub(crate) fn missing_feature_evidence(
    name: &str,
    analysis: &EcgAnalysis,
    fs_hz: f32,
    config: &EvidenceConfig,
) -> EvidenceItem {
    EvidenceItem {
        id: "ev-missing-feature".into(),
        scope: Some(EvidenceScope::Quality),
        observation_id: None,
        locator: Some(feature_locator(analysis, fs_hz, &config.channel)),
        claim: format!(
            "La feature requerida '{}' no fue medida por exam-ecg.",
            name
        ),
        direction: Direction::Uncertain,
        contribution: None,
        method: "feature_presence_gate/v1".into(),
        source_ids: vec![SOURCE_ID.into()],
        limitations: limitations(),
    }
}

pub(crate) fn recommendation(
    action: RecommendationAction,
    evidence_ids: Vec<String>,
    reason: &str,
) -> Recommendation {
    Recommendation {
        action,
        evidence_ids,
        caveats: vec![
            CAVEAT.into(),
            reason.into(),
            "Sin tratamiento ni prioridad clínica automática.".into(),
        ],
    }
}

pub(crate) fn evidence_ids(evidence: &[EvidenceItem]) -> Vec<String> {
    evidence.iter().map(|item| item.id.clone()).collect()
}

fn limitations() -> Vec<String> {
    LIMITATIONS.iter().map(|item| (*item).into()).collect()
}

fn feature_index(name: &str) -> usize {
    [
        "mean_frequency_hz",
        "mean_rr_samples",
        "mean_rr_seconds",
        "sdnn_seconds",
        "rmssd_seconds",
        "coefficient_of_variation",
        "pnn50",
    ]
    .iter()
    .position(|known| *known == name)
    .unwrap_or(usize::MAX)
}
