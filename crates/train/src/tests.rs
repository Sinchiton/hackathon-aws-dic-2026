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
}

#[test]
fn same_seed_produces_the_same_artifact_and_metrics() {
    let dataset = fixture();
    let first = train(&dataset, &TrainConfig::default()).unwrap();
    let second = train(&dataset, &TrainConfig::default()).unwrap();
    assert_eq!(first.artifact, second.artifact);
    assert_eq!(first.metrics, second.metrics);
}
