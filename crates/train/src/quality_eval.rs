use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use vitalgraph_model::ModelArtifact;

use crate::{
    class_metrics::{record_for_group, REAL_CLASSES},
    metrics::ConfusionMatrix,
    metrics_math::{add_prediction, classification_metrics, rate},
    ClassRecord, Sample, TrainError,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QualityGateClassMetrics {
    pub total: usize,
    pub abstained_count: usize,
    pub abstention_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QualityGateTestMetrics {
    pub total: usize,
    pub abstained_count: usize,
    pub evaluated_count: usize,
    pub coverage: f64,
    pub sensitivity: Option<f64>,
    pub specificity: Option<f64>,
    pub noisy_not_abstained_marked_positive_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QualityGateEvaluation {
    pub by_class: BTreeMap<String, QualityGateClassMetrics>,
    pub test: QualityGateTestMetrics,
}

pub(crate) fn evaluate_quality_gate(
    artifact: &ModelArtifact,
    samples: &[Sample],
    records: &[ClassRecord],
    test_groups: &BTreeSet<String>,
    threshold: f64,
    abstention_margin: Option<f64>,
) -> Result<QualityGateEvaluation, TrainError> {
    let mut by_class = REAL_CLASSES
        .into_iter()
        .map(|class| {
            (
                class.to_owned(),
                QualityGateClassMetrics {
                    total: 0,
                    abstained_count: 0,
                    abstention_rate: 0.0,
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut matrix = ConfusionMatrix::default();
    let mut evaluated_count = 0;
    let mut abstained_count = 0;
    let mut noisy_not_abstained_marked_positive_count = 0;
    for sample in samples {
        let record = record_for_group(records, &sample.group_id);
        if let Some(record) = record {
            if let Some(class_metrics) = by_class.get_mut(&record.class) {
                class_metrics.total += 1;
            }
        }
        let score = artifact.predict(&sample.features)?.score;
        let gate_abstains = !record.is_some_and(|record| record.fit_for_analysis);
        let margin_abstains = abstention_margin
            .is_some_and(|margin| margin > 0.0 && (score - threshold).abs() < margin);
        if gate_abstains || margin_abstains {
            abstained_count += 1;
            if gate_abstains {
                if let Some(record) = record {
                    if let Some(class_metrics) = by_class.get_mut(&record.class) {
                        class_metrics.abstained_count += 1;
                    }
                }
            }
        } else {
            evaluated_count += 1;
            let predicted_positive = score >= threshold;
            add_prediction(&mut matrix, sample.label, predicted_positive);
            if record.is_some_and(|record| record.class == "~") && predicted_positive {
                noisy_not_abstained_marked_positive_count += 1;
            }
        }
    }
    let feature_groups = samples
        .iter()
        .map(|sample| sample.group_id.as_str())
        .collect::<BTreeSet<_>>();
    for record in records.iter().filter(|record| {
        test_groups.contains(&record.group_id) && !feature_groups.contains(record.group_id.as_str())
    }) {
        if let Some(class_metrics) = by_class.get_mut(&record.class) {
            class_metrics.total += 1;
            class_metrics.abstained_count += 1;
        }
        abstained_count += 1;
    }
    for class_metrics in by_class.values_mut() {
        class_metrics.abstention_rate = rate(class_metrics.abstained_count, class_metrics.total);
    }
    let total = evaluated_count + abstained_count;
    let classified = classification_metrics(matrix, None);
    Ok(QualityGateEvaluation {
        by_class,
        test: QualityGateTestMetrics {
            total,
            abstained_count,
            evaluated_count,
            coverage: rate(evaluated_count, total),
            sensitivity: classified.sensitivity,
            specificity: classified.specificity,
            noisy_not_abstained_marked_positive_count,
        },
    })
}
