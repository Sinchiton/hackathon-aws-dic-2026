use super::*;

fn synthetic_fixture() -> ModelArtifact {
    ModelArtifact::new(
        "1",
        "synthetic-fixture",
        "0.1.0",
        vec!["f1".into(), "f2".into()],
        "synthetic_target",
        vec!["negative".into(), "positive".into()],
        vec![10.0, 2.0],
        vec![2.0, 4.0],
        vec![0.5, -1.25],
        0.2,
    )
    .expect("fixture sintético válido")
}

#[test]
fn prediction_reconstructs_logit_with_explicit_tolerance() {
    let prediction = synthetic_fixture()
        .predict(&[14.0, 6.0])
        .expect("inferencia");
    let reconstructed = prediction.reconstructed_logit();
    assert_eq!(prediction.score_kind, SCORE_KIND);
    assert!((prediction.logit - reconstructed).abs() <= 1e-12);
    assert_eq!(prediction.contributions[0].logit_contribution, 1.0);
    assert_eq!(prediction.contributions[1].logit_contribution, -1.25);
}

#[test]
fn checksum_and_feature_order_are_verified() {
    let fixture = synthetic_fixture();
    let mut value: serde_json::Value = serde_json::to_value(&fixture).expect("JSON");
    value["coefficients"][0] = serde_json::json!(0.75);
    let tampered = serde_json::to_string(&value).expect("JSON");
    assert!(matches!(
        ModelArtifact::from_json(&tampered),
        Err(ModelError::ChecksumMismatch { .. })
    ));
    let json = serde_json::to_string(&fixture).expect("JSON");
    let wrong_order = vec!["f2".to_owned(), "f1".to_owned()];
    assert!(matches!(
        ModelArtifact::load_verified(&json, &wrong_order),
        Err(ModelError::FeatureOrderMismatch { .. })
    ));
}

#[test]
fn rejects_inconsistent_lengths_and_nan() {
    let mut fixture = synthetic_fixture();
    fixture.means.pop();
    assert!(matches!(
        fixture.verify(),
        Err(ModelError::LengthMismatch { .. })
    ));
    let nan = ModelArtifact::new(
        "1",
        "synthetic-fixture",
        "0.1.0",
        vec!["f1".into()],
        "target",
        vec!["negative".into(), "positive".into()],
        vec![f64::NAN],
        vec![1.0],
        vec![1.0],
        0.0,
    );
    assert!(matches!(nan, Err(ModelError::NonFinite { .. })));
}
