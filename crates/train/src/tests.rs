use super::*;

fn fixture() -> CsvDataset {
    let mut dataset =
        CsvDataset::from_csv(&generate_synthetic_csv(&SyntheticConfig::default()).unwrap())
            .unwrap();
    dataset.data_provenance = "synthetic_fixture_only".into();
    dataset
}

#[test]
fn split_never_leaks_a_group() {
    let dataset = fixture();
    let split = split_by_group(&dataset.samples, 42).unwrap();
    let groups = |indices: &[usize]| {
        indices
            .iter()
            .map(|index| dataset.samples[*index].group_id.clone())
            .collect::<std::collections::BTreeSet<_>>()
    };
    let train = groups(&split.train);
    let valid = groups(&split.valid);
    let test = groups(&split.test);
    assert!(train.is_disjoint(&valid));
    assert!(train.is_disjoint(&test));
    assert!(valid.is_disjoint(&test));
}

#[test]
fn split_is_stratified_when_group_layout_allows_it() {
    let dataset = fixture();
    let split = split_by_group(&dataset.samples, 42).unwrap();
    for indices in [&split.train, &split.valid, &split.test] {
        let labels = indices
            .iter()
            .map(|&index| dataset.samples[index].label)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(labels, [0, 1].into_iter().collect());
    }
}

#[test]
fn normalization_uses_only_train_samples() {
    let samples = vec![
        Sample {
            group_id: "train".into(),
            label: 0,
            features: vec![2.0, 4.0],
        },
        Sample {
            group_id: "train".into(),
            label: 1,
            features: vec![4.0, 8.0],
        },
    ];
    let normalization = Normalization::fit(&samples, 2).unwrap();
    assert_eq!(normalization.means, vec![3.0, 6.0]);
    assert_eq!(normalization.std_devs, vec![1.0, 2.0]);
}

#[test]
fn artifact_loads_verifies_and_reconstructs_logit() {
    let trained = train(&fixture(), &TrainConfig::default()).unwrap();
    let json = serde_json::to_string(&trained.artifact).unwrap();
    let loaded = vitalgraph_model::ModelArtifact::from_json(&json).unwrap();
    let prediction = loaded.predict(&fixture().samples[0].features).unwrap();
    assert!((prediction.logit - prediction.reconstructed_logit()).abs() < 1e-12);
    assert_eq!(loaded, trained.artifact);
    assert_eq!(loaded.decision_threshold, trained.metrics.threshold);
}

#[test]
fn undefined_metrics_are_serialized_as_null() {
    let artifact = vitalgraph_model::ModelArtifact::new(
        "1.1",
        "metrics-fixture",
        "0.1.0",
        vec!["feature".into()],
        "target",
        vec!["negative".into(), "positive".into()],
        vec![0.0],
        vec![1.0],
        vec![1.0],
        0.0,
    )
    .unwrap();
    let samples = vec![
        Sample {
            group_id: "negative".into(),
            label: 0,
            features: vec![-1.0],
        },
        Sample {
            group_id: "negative".into(),
            label: 0,
            features: vec![-2.0],
        },
    ];
    let metrics = crate::metrics::evaluate_set(&artifact, &samples, 0.5, None).unwrap();
    assert_eq!(metrics.sensitivity, None);
    assert_eq!(metrics.precision_positive, None);
    assert_eq!(metrics.f1_positive, None);
    let json = serde_json::to_value(metrics).unwrap();
    assert!(json["sensitivity"].is_null());
    assert!(json["precision_positive"].is_null());
    assert!(json["f1_positive"].is_null());
}

#[test]
fn threshold_selection_handles_a_large_validation_set() {
    let artifact = vitalgraph_model::ModelArtifact::new(
        "1.1",
        "threshold-fixture",
        "0.1.0",
        vec!["feature".into()],
        "target",
        vec!["negative".into(), "positive".into()],
        vec![0.0],
        vec![1.0],
        vec![1.0],
        0.0,
    )
    .unwrap();
    let samples = (0..10_000)
        .map(|index| {
            let feature = index as f64 / 10_000.0 * 8.0 - 4.0;
            Sample {
                group_id: format!("validation-{index}"),
                label: u8::from(feature >= 0.0),
                features: vec![feature],
            }
        })
        .collect::<Vec<_>>();
    let threshold = crate::metrics::select_threshold(&artifact, &samples).unwrap();
    assert!(threshold.is_finite());
    assert!((0.0..=1.0).contains(&threshold));
}

#[test]
fn same_seed_produces_the_same_artifact_and_metrics() {
    let dataset = fixture();
    let first = train(&dataset, &TrainConfig::default()).unwrap();
    let second = train(&dataset, &TrainConfig::default()).unwrap();
    assert_eq!(first.artifact, second.artifact);
    assert_eq!(first.metrics, second.metrics);
}
