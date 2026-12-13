use super::*;

fn synthetic_fixture() -> ModelArtifact {
    ModelArtifact::new(
        "1.1",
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
fn decision_threshold_is_verified_and_included_in_checksum() {
    let fixture = synthetic_fixture()
        .with_decision_threshold(0.75)
        .expect("umbral válido");
    let mut value: serde_json::Value = serde_json::to_value(&fixture).expect("JSON");
    value["decision_threshold"] = serde_json::json!(0.25);
    let tampered = serde_json::to_string(&value).expect("JSON");
    assert!(matches!(
        ModelArtifact::from_json(&tampered),
        Err(ModelError::ChecksumMismatch { .. })
    ));

    let mut invalid = fixture.clone();
    invalid.decision_threshold = f64::NAN;
    assert!(matches!(
        invalid.verify(),
        Err(ModelError::InvalidDecisionThreshold(_))
    ));
    invalid.decision_threshold = 1.01;
    assert!(matches!(
        invalid.verify(),
        Err(ModelError::InvalidDecisionThreshold(_))
    ));
}

#[test]
fn schema_1_0_without_threshold_uses_engineering_default() {
    #[derive(serde::Serialize)]
    struct LegacyUnsigned<'a> {
        schema_version: &'a str,
        model_id: &'a str,
        model_version: &'a str,
        feature_order: &'a [String],
        target: &'a str,
        classes: &'a [String],
        means: &'a [f64],
        std_devs: &'a [f64],
        coefficients: &'a [f64],
        intercept: f64,
    }

    let fixture = synthetic_fixture();
    let mut value: serde_json::Value = serde_json::to_value(&fixture).expect("JSON");
    value["schema_version"] = serde_json::json!("1.0");
    value
        .as_object_mut()
        .expect("objeto")
        .remove("decision_threshold");
    let payload = LegacyUnsigned {
        schema_version: "1.0",
        model_id: &fixture.model_id,
        model_version: &fixture.model_version,
        feature_order: &fixture.feature_order,
        target: &fixture.target,
        classes: &fixture.classes,
        means: &fixture.means,
        std_devs: &fixture.std_devs,
        coefficients: &fixture.coefficients,
        intercept: fixture.intercept,
    };
    use sha2::{Digest, Sha256};
    value["checksum_sha256"] = serde_json::json!(format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&payload).expect("payload"))
    ));
    let loaded = ModelArtifact::from_json(&serde_json::to_string(&value).expect("JSON"))
        .expect("artefacto 1.0 compatible");
    assert_eq!(loaded.schema_version, "1.0");
    assert_eq!(loaded.decision_threshold, 0.5);
}

#[test]
fn verified_model_reuses_verified_artifact_for_predictions() {
    let fixture = synthetic_fixture();
    let verified = fixture.clone().into_verified().expect("verificado");
    assert_eq!(verified.artifact(), &fixture);
    assert_eq!(
        verified.predict(&[14.0, 6.0]).unwrap(),
        fixture.predict(&[14.0, 6.0]).unwrap()
    );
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

/// Regresión: sin `float_roundtrip` en serde_json, parsear f64 puede errar por 1 ULP y
/// romper el checksum de artefactos reales al recargarlos (p. ej. en la Lambda).
#[test]
fn artifact_with_awkward_floats_survives_json_roundtrip() {
    let means = vec![
        1.2682723643180291,
        0.5631045463663615,
        0.768142818605484,
        0.25714323596631566,
        0.3849684034082857,
    ];
    let std_devs = vec![
        1.5723785584307324,
        1.6456465635775939,
        2.285275198824278,
        0.3095717712197452,
        0.3465299070935541,
    ];
    let coefficients = vec![
        -0.3808065375493918,
        -0.06541825862890426,
        -0.13585694140344898,
        -0.2691698886319171,
        1.7442927586454742,
    ];
    let artifact = ModelArtifact::new_with_threshold(
        "1.1",
        "roundtrip",
        "0.1.0",
        (0..5).map(|index| format!("f{index}")).collect(),
        "target",
        vec!["negative".into(), "positive".into()],
        means,
        std_devs,
        coefficients,
        -0.8643091741648884,
        0.7529626046741937,
    )
    .expect("artefacto válido");
    let json = serde_json::to_string_pretty(&artifact).expect("JSON");
    let reloaded = ModelArtifact::from_json(&json).expect("el checksum debe sobrevivir al JSON");
    assert_eq!(reloaded, artifact);
}
