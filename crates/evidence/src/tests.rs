use super::*;
use vitalgraph_core::{AbstainReason, Direction, Locator, RecommendationAction};
use vitalgraph_model::ModelArtifact;

fn pulse_train(intervals: &[usize], length: usize) -> Vec<f32> {
    let mut signal = vec![0.0; length];
    let mut center = 80;
    for interval in intervals {
        for offset in -8..=8 {
            let index = (center as isize + offset) as usize;
            if index < signal.len() {
                signal[index] += 1.0 - offset.unsigned_abs() as f32 / 9.0;
            }
        }
        center += interval;
    }
    signal
}

fn artifact(features: Vec<&str>, coefficients: Vec<f64>) -> ModelArtifact {
    ModelArtifact::new_with_threshold(
        "1",
        "synthetic-ecg",
        "0.1.0",
        features.into_iter().map(str::to_owned).collect(),
        "synthetic_pattern",
        vec!["negative".into(), "positive".into()],
        vec![0.0; coefficients.len()],
        vec![1.0; coefficients.len()],
        coefficients,
        0.0,
        0.9, // umbral de ingeniería de la fixture, no clínico
    )
    .expect("artefacto sintético válido")
}

#[test]
fn irregular_synthetic_pattern_produces_positive_review_and_traceable_evidence() {
    let signal = pulse_train(&[90, 110, 80, 120], 500);
    let report = EvidenceEngine::default()
        .analyze(
            &signal,
            100.0,
            &artifact(vec!["pnn50"], vec![8.0]),
            "case-positive",
        )
        .expect("pipeline exam-ecg -> model -> evidence");
    assert_eq!(report.recommendation.action, RecommendationAction::REVIEW);
    assert!(report.prediction.is_some());
    assert!(report
        .evidence
        .iter()
        .any(|item| item.direction == Direction::Support));
    assert!(report.evidence.iter().any(|item| matches!(
        item.locator,
        Some(Locator::Signal {
            start_sample,
            end_sample,
            ..
        }) if start_sample > 0 && end_sample > start_sample
    )));
    assert_eq!(report.abstain_reason, None);
}

#[test]
fn regular_synthetic_pattern_stays_routine_review() {
    let signal = pulse_train(&[100, 100, 100, 100], 520);
    let report = EvidenceEngine::default()
        .analyze(
            &signal,
            100.0,
            &artifact(vec!["coefficient_of_variation"], vec![8.0]),
            "case-regular",
        )
        .expect("regular synthetic case");
    assert_eq!(
        report.recommendation.action,
        RecommendationAction::ROUTINE_REVIEW
    );
    assert!(report.prediction.is_some());
}

#[test]
fn noisy_signal_abstains_without_prediction() {
    let signal: Vec<f32> = (0..500)
        .map(|index| if index % 2 == 0 { 1.0 } else { -1.0 })
        .collect();
    let report = EvidenceEngine::default()
        .analyze(
            &signal,
            100.0,
            &artifact(vec!["pnn50"], vec![1.0]),
            "case-noise",
        )
        .expect("noise is a reportable abstention");
    assert_eq!(report.abstain_reason, Some(AbstainReason::Noise));
    assert!(report.prediction.is_none());
    assert_eq!(
        report.recommendation.action,
        RecommendationAction::REACQUIRE_FOR_REVIEW
    );
}

#[test]
fn real_a03081_abstains_without_model_score() {
    #[derive(serde::Deserialize)]
    struct Case {
        sampling_hz: f32,
        signal_mv: Vec<f32>,
    }
    let case: Case = serde_json::from_str(include_str!("../../../data/cases/case-irregular.json"))
        .expect("caso A03081 válido");
    let report = EvidenceEngine::default()
        .analyze(
            &case.signal_mv,
            case.sampling_hz,
            &artifact(vec!["pnn50"], vec![8.0]),
            "case-irregular",
        )
        .expect("A03081 es analizable como reporte");
    assert_eq!(
        report.abstain_reason,
        Some(AbstainReason::InsufficientBeats)
    );
    assert!(report.prediction.is_none());
    assert_eq!(
        report.recommendation.action,
        RecommendationAction::REACQUIRE_FOR_REVIEW
    );
}

#[test]
fn missing_feature_abstains_with_indeterminate_recommendation() {
    let signal = pulse_train(&[100, 100, 100, 100], 520);
    let report = EvidenceEngine::default()
        .analyze(
            &signal,
            100.0,
            &artifact(vec!["not_measured"], vec![1.0]),
            "case-missing",
        )
        .expect("missing feature is a reportable abstention");
    assert_eq!(report.abstain_reason, Some(AbstainReason::MissingVariables));
    assert!(report.prediction.is_none());
    assert_eq!(
        report.recommendation.action,
        RecommendationAction::INDETERMINATE
    );
    assert!(report
        .evidence
        .iter()
        .any(|item| item.id == "ev-missing-feature"));
}

#[test]
fn template_narrator_uses_only_report_facts() {
    let report = EvidenceEngine::default()
        .analyze(
            &pulse_train(&[90, 110, 80, 120], 500),
            100.0,
            &artifact(vec!["pnn50"], vec![8.0]),
            "case-narrated",
        )
        .expect("narrator fixture");
    let text = TemplateNarrator.narrate(&report);
    let prediction = report.prediction.as_ref().expect("measured prediction");
    assert!(text.contains(&format!("{:.4}", prediction.score)));
    assert!(!text.contains("case-narrated"));
    assert!(!text.contains("RawScore"));
    assert!(text.contains("no calibrado"));
    assert!(text.contains("no es un diagnóstico"));
    assert!(!text.contains("No detectado no equivale a sano"));
}
