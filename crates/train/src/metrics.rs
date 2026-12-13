use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use vitalgraph_model::ModelArtifact;

use crate::{
    class_metrics::{record_for_group, should_abstain, should_abstain_label_assisted},
    metrics_math::{add_prediction, auc, classification_metrics, rate},
    quality_eval::QualityGateEvaluation,
    ClassRecord, Sample, TrainError,
};

pub(crate) use crate::metrics_math::{
    select_threshold, select_threshold_with_annotations, threshold_curve,
};

pub const TRAINING_DISCLAIMER: &str =
    "no clínico; split por registro sin ID de paciente; el test oficial del Challenge es privado";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ConfusionMatrix {
    pub true_negative: usize,
    pub false_positive: usize,
    pub false_negative: usize,
    pub true_positive: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ClassificationMetrics {
    pub confusion_matrix: ConfusionMatrix,
    pub sensitivity: Option<f64>,
    pub specificity: Option<f64>,
    pub precision: Option<f64>,
    pub f1: Option<f64>,
    pub auc: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ClassMetrics {
    pub count: usize,
    pub covered_count: usize,
    pub abstained_count: usize,
    pub marked_positive_count: usize,
    pub coverage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassWeighting {
    pub strategy: String,
    pub negative: f64,
    pub positive: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThresholdMetrics {
    pub threshold: f64,
    pub sensitivity: Option<f64>,
    pub specificity: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetMetrics {
    pub abstention_source: String,
    pub count: usize,
    pub positive_count: usize,
    pub negative_count: usize,
    pub evaluated_count: usize,
    pub abstained_count: usize,
    pub coverage: f64,
    pub abstention_rate: f64,
    pub confusion_matrix: ConfusionMatrix,
    pub sensitivity: Option<f64>,
    pub specificity: Option<f64>,
    pub precision: Option<f64>,
    pub precision_positive: Option<f64>,
    pub precision_negative: Option<f64>,
    pub f1_positive: Option<f64>,
    pub f1_negative: Option<f64>,
    pub auc: Option<f64>,
    pub covered: ClassificationMetrics,
    pub with_abstentions_counted: ClassificationMetrics,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MetricsReport {
    pub schema_version: String,
    pub data_provenance: String,
    pub seed: u64,
    pub threshold: f64,
    pub abstention_margin: Option<f64>,
    pub class_weighting: ClassWeighting,
    pub train: SetMetrics,
    pub valid: SetMetrics,
    pub test: SetMetrics,
    pub test_class_metrics: BTreeMap<String, ClassMetrics>,
    pub label_assisted: LabelAssistedEvaluation,
    pub quality_gate_eval: QualityGateEvaluation,
    pub threshold_curve: Vec<ThresholdMetrics>,
    pub abstention_policy: String,
    pub disclaimer: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabelAssistedEvaluation {
    pub abstention_source: String,
    pub train: SetMetrics,
    pub valid: SetMetrics,
    pub test: SetMetrics,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ScoredSample {
    pub score: f64,
    pub label: u8,
}

#[cfg(test)]
pub(crate) fn evaluate_set(
    artifact: &ModelArtifact,
    samples: &[Sample],
    threshold: f64,
    abstention_margin: Option<f64>,
) -> Result<SetMetrics, TrainError> {
    evaluate_set_with_annotations(
        artifact,
        samples,
        &[],
        &BTreeSet::new(),
        threshold,
        abstention_margin,
        false,
    )
}

pub(crate) fn evaluate_set_with_annotations(
    artifact: &ModelArtifact,
    samples: &[Sample],
    records: &[ClassRecord],
    groups: &BTreeSet<String>,
    threshold: f64,
    abstention_margin: Option<f64>,
    label_assisted: bool,
) -> Result<SetMetrics, TrainError> {
    let mut all_scored = Vec::with_capacity(samples.len());
    let mut covered_scored = Vec::with_capacity(samples.len());
    let mut covered_matrix = ConfusionMatrix::default();
    let mut all_matrix = ConfusionMatrix::default();
    for sample in samples {
        let scored = ScoredSample {
            score: artifact.predict(&sample.features)?.score,
            label: sample.label,
        };
        let margin_abstains = abstention_margin
            .is_some_and(|margin| margin > 0.0 && (scored.score - threshold).abs() < margin);
        let annotated_abstains = if label_assisted {
            should_abstain_label_assisted(record_for_group(records, &sample.group_id))
        } else {
            should_abstain(record_for_group(records, &sample.group_id))
        };
        let abstains = margin_abstains || annotated_abstains;
        all_scored.push(scored);
        add_prediction(
            &mut all_matrix,
            scored.label,
            !abstains && scored.score >= threshold,
        );
        if !abstains {
            add_prediction(&mut covered_matrix, scored.label, scored.score >= threshold);
            covered_scored.push(scored);
        }
    }
    let feature_groups = samples
        .iter()
        .map(|sample| sample.group_id.as_str())
        .collect::<BTreeSet<_>>();
    let extra_records = records
        .iter()
        .filter(|record| {
            groups.contains(&record.group_id) && !feature_groups.contains(record.group_id.as_str())
        })
        .collect::<Vec<_>>();
    for record in &extra_records {
        add_prediction(
            &mut all_matrix,
            crate::class_metrics::class_label(record),
            false,
        );
    }
    let count = samples.len() + extra_records.len();
    let positive_count = samples.iter().filter(|sample| sample.label == 1).count()
        + extra_records
            .iter()
            .filter(|record| crate::class_metrics::class_label(record) == 1)
            .count();
    Ok(SetMetrics::from_classifications(
        count,
        positive_count,
        if label_assisted {
            "label_assisted"
        } else {
            "quality_gate"
        },
        classification_metrics(covered_matrix, auc(&covered_scored)),
        classification_metrics(all_matrix, auc(&all_scored)),
    ))
}

impl SetMetrics {
    fn from_classifications(
        count: usize,
        positive_count: usize,
        abstention_source: &str,
        covered: ClassificationMetrics,
        with_abstentions_counted: ClassificationMetrics,
    ) -> Self {
        let evaluated_count = matrix_count(&covered.confusion_matrix);
        let abstained_count = count.saturating_sub(evaluated_count);
        let negative_count = count.saturating_sub(positive_count);
        Self {
            abstention_source: abstention_source.to_owned(),
            count,
            positive_count,
            negative_count,
            evaluated_count,
            abstained_count,
            coverage: rate(evaluated_count, count),
            abstention_rate: rate(abstained_count, count),
            confusion_matrix: covered.confusion_matrix.clone(),
            sensitivity: covered.sensitivity,
            specificity: covered.specificity,
            precision: covered.precision,
            precision_positive: covered.precision,
            precision_negative: negative_precision(&covered.confusion_matrix),
            f1_positive: covered.f1,
            f1_negative: negative_f1(&covered.confusion_matrix),
            auc: covered.auc,
            covered,
            with_abstentions_counted,
        }
    }
}

fn matrix_count(matrix: &ConfusionMatrix) -> usize {
    matrix.true_negative + matrix.false_positive + matrix.false_negative + matrix.true_positive
}

fn negative_precision(matrix: &ConfusionMatrix) -> Option<f64> {
    rate_option(
        matrix.true_negative,
        matrix.true_negative + matrix.false_negative,
    )
}

fn negative_f1(matrix: &ConfusionMatrix) -> Option<f64> {
    let precision = negative_precision(matrix);
    let recall = rate_option(
        matrix.true_negative,
        matrix.true_negative + matrix.false_positive,
    );
    let (precision, recall) = precision.zip(recall)?;
    let denominator = precision + recall;
    (denominator != 0.0).then_some(2.0 * precision * recall / denominator)
}

fn rate_option(numerator: usize, denominator: usize) -> Option<f64> {
    (denominator != 0).then_some(numerator as f64 / denominator as f64)
}
