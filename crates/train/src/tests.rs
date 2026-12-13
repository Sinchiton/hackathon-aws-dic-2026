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

#[test]
fn classes_csv_parses_non_analyzable_records() {
    let classes = ClassDataset::from_csv(
        "group_id,class,quality_score,fit_for_analysis,abstain_reason\n\
         g-a,A,0.91,true,\n\
         g-noise,~,0.12,false,ruido\n",
    )
    .unwrap();
    assert_eq!(classes.records.len(), 2);
    assert_eq!(classes.records[0].class, "A");
    assert_eq!(classes.records[0].quality_score, Some(0.91));
    assert!(!classes.records[1].fit_for_analysis);
    assert_eq!(classes.records[1].abstain_reason.as_deref(), Some("ruido"));
    assert_eq!(classes.records[0].noise_ratio, None);
}

#[test]
fn classes_csv_accepts_optional_noise_ratio_at_the_end() {
    let classes = ClassDataset::from_csv(
        "group_id,class,quality_score,fit_for_analysis,abstain_reason,noise_ratio\n\
         g-a,A,0.91,true,,0.14\n\
         g-noise,~,0.12,false,ruido,\n",
    )
    .unwrap();
    assert_eq!(classes.records[0].noise_ratio, Some(0.14));
    assert_eq!(classes.records[1].noise_ratio, None);
}

#[test]
fn quality_gate_abstention_does_not_depend_on_noisy_label() {
    let usable = ClassRecord {
        group_id: "g".into(),
        class: "N".into(),
        quality_score: Some(0.8),
        fit_for_analysis: true,
        abstain_reason: None,
        noise_ratio: Some(0.2),
    };
    let mut relabeled = usable.clone();
    relabeled.class = "~".into();
    assert_eq!(
        crate::class_metrics::should_abstain(Some(&usable)),
        crate::class_metrics::should_abstain(Some(&relabeled))
    );
    assert!(!crate::class_metrics::should_abstain(Some(&usable)));
    assert!(crate::class_metrics::should_abstain_label_assisted(Some(
        &relabeled
    )));
}

#[test]
fn report_contains_auc_curve_classes_weights_and_disclaimer() {
    let mut dataset = fixture();
    dataset.class_records = dataset
        .samples
        .iter()
        .enumerate()
        .filter(|(index, _)| index % 8 == 0)
        .map(|(index, sample)| ClassRecord {
            group_id: sample.group_id.clone(),
            class: if index % 16 == 0 { "A" } else { "N" }.into(),
            quality_score: Some(0.9),
            fit_for_analysis: true,
            abstain_reason: None,
            noise_ratio: None,
        })
        .collect();
    dataset.class_records.push(ClassRecord {
        group_id: "noise-only".into(),
        class: "~".into(),
        quality_score: Some(0.1),
        fit_for_analysis: false,
        abstain_reason: Some("ruido".into()),
        noise_ratio: Some(1.2),
    });
    let trained = train(&dataset, &TrainConfig::default()).unwrap();
    assert_eq!(trained.metrics.threshold_curve.len(), 21);
    assert!(trained.metrics.test.auc.is_some());
    assert_eq!(trained.metrics.test_class_metrics.len(), 4);
    assert!(trained.metrics.test_class_metrics.contains_key("N"));
    assert!(trained.metrics.test_class_metrics.contains_key("A"));
    assert_eq!(
        trained.metrics.class_weighting.strategy,
        "balanced_by_train_class_frequency"
    );
    assert!(trained.metrics.disclaimer.contains("no clínico"));
    assert!(trained.metrics.test.count >= trained.metrics.test.evaluated_count);
    assert_eq!(trained.metrics.test.abstention_source, "quality_gate");
    assert_eq!(
        trained.metrics.label_assisted.abstention_source,
        "label_assisted"
    );
    assert_eq!(
        trained.metrics.quality_gate_eval.by_class.len(),
        crate::class_metrics::REAL_CLASSES.len()
    );
}

#[test]
fn class_weight_matches_only_the_train_frequency() {
    let dataset = fixture();
    let split = split_by_group(&dataset.samples, TrainConfig::default().seed).unwrap();
    let train_samples = split
        .train
        .iter()
        .map(|&index| &dataset.samples[index])
        .collect::<Vec<_>>();
    let positive = train_samples
        .iter()
        .filter(|sample| sample.label == 1)
        .count();
    let negative = train_samples.len() - positive;
    let trained = train(&dataset, &TrainConfig::default()).unwrap();
    let total = train_samples.len() as f64;
    assert!(
        (trained.metrics.class_weighting.positive - total / (2.0 * positive as f64)).abs() < 1e-12
    );
    assert!(
        (trained.metrics.class_weighting.negative - total / (2.0 * negative as f64)).abs() < 1e-12
    );
}

#[test]
fn changing_only_test_features_does_not_change_normalization_or_threshold() {
    let dataset = fixture();
    let split = split_by_group(&dataset.samples, TrainConfig::default().seed).unwrap();
    let mut changed = dataset.clone();
    for index in split.test {
        changed.samples[index].features[0] += 10_000.0;
    }
    let original = train(&dataset, &TrainConfig::default()).unwrap();
    let mutated = train(&changed, &TrainConfig::default()).unwrap();
    assert_eq!(original.normalization, mutated.normalization);
    assert_eq!(
        original.artifact.coefficients,
        mutated.artifact.coefficients
    );
    assert_eq!(original.artifact.intercept, mutated.artifact.intercept);
    assert_eq!(original.metrics.threshold, mutated.metrics.threshold);
}
