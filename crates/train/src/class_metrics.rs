use std::collections::{BTreeMap, BTreeSet};

use vitalgraph_model::ModelArtifact;

use crate::{ClassMetrics, ClassRecord, Sample, TrainError};

pub(crate) const REAL_CLASSES: [&str; 4] = ["N", "A", "O", "~"];

pub(crate) fn record_for_group<'a>(
    records: &'a [ClassRecord],
    group_id: &str,
) -> Option<&'a ClassRecord> {
    records.iter().find(|record| record.group_id == group_id)
}

pub(crate) fn should_abstain(record: Option<&ClassRecord>) -> bool {
    record.is_some_and(|record| !record.fit_for_analysis)
}

pub(crate) fn should_abstain_label_assisted(record: Option<&ClassRecord>) -> bool {
    should_abstain(record) || record.is_some_and(|record| record.class == "~")
}

pub(crate) fn class_label(record: &ClassRecord) -> u8 {
    u8::from(record.class == "A")
}

pub(crate) fn evaluate_classes(
    artifact: &ModelArtifact,
    samples: &[Sample],
    records: &[ClassRecord],
    test_groups: &BTreeSet<String>,
    threshold: f64,
    abstention_margin: Option<f64>,
    label_assisted: bool,
) -> Result<BTreeMap<String, ClassMetrics>, TrainError> {
    let mut output = REAL_CLASSES
        .into_iter()
        .map(|class| (class.to_owned(), ClassMetrics::default()))
        .collect::<BTreeMap<_, _>>();
    let feature_groups = samples
        .iter()
        .map(|sample| sample.group_id.as_str())
        .collect::<BTreeSet<_>>();
    for sample in samples {
        let Some(record) = record_for_group(records, &sample.group_id) else {
            continue;
        };
        let Some(metrics) = output.get_mut(&record.class) else {
            continue;
        };
        metrics.count += 1;
        let score = artifact.predict(&sample.features)?.score;
        let label_abstained = if label_assisted {
            should_abstain_label_assisted(Some(record))
        } else {
            should_abstain(Some(record))
        };
        let abstained = label_abstained
            || abstention_margin
                .is_some_and(|margin| margin > 0.0 && (score - threshold).abs() < margin);
        if abstained {
            metrics.abstained_count += 1;
        } else {
            metrics.covered_count += 1;
            if score >= threshold {
                metrics.marked_positive_count += 1;
            }
        }
    }
    for record in records.iter().filter(|record| {
        test_groups.contains(&record.group_id) && !feature_groups.contains(record.group_id.as_str())
    }) {
        if let Some(metrics) = output.get_mut(&record.class) {
            metrics.count += 1;
            metrics.abstained_count += 1;
        }
    }
    for metrics in output.values_mut() {
        metrics.coverage = if metrics.count == 0 {
            0.0
        } else {
            metrics.covered_count as f64 / metrics.count as f64
        };
    }
    Ok(output)
}
