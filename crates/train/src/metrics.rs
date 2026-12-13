use serde::{Deserialize, Serialize};
use vitalgraph_model::ModelArtifact;

use crate::{Sample, TrainError};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ConfusionMatrix {
    pub true_negative: usize,
    pub false_positive: usize,
    pub false_negative: usize,
    pub true_positive: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetMetrics {
    pub count: usize,
    pub positive_count: usize,
    pub negative_count: usize,
    pub evaluated_count: usize,
    pub abstained_count: usize,
    pub coverage: f64,
    pub abstention_rate: f64,
    pub confusion_matrix: ConfusionMatrix,
    pub sensitivity: f64,
    pub specificity: f64,
    pub precision: f64,
    pub precision_positive: f64,
    pub precision_negative: f64,
    pub f1_positive: f64,
    pub f1_negative: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MetricsReport {
    pub schema_version: String,
    pub data_provenance: String,
    pub seed: u64,
    pub threshold: f64,
    pub abstention_margin: Option<f64>,
    pub train: SetMetrics,
    pub valid: SetMetrics,
    pub test: SetMetrics,
}

pub(crate) fn evaluate_set(
    artifact: &ModelArtifact,
    samples: &[Sample],
    threshold: f64,
    abstention_margin: Option<f64>,
) -> Result<SetMetrics, TrainError> {
    let mut matrix = ConfusionMatrix::default();
    let mut positive_count = 0;
    for sample in samples {
        positive_count += usize::from(sample.label == 1);
        let score = artifact.predict(&sample.features)?.score;
        let abstain = abstention_margin
            .is_some_and(|margin| margin > 0.0 && (score - threshold).abs() < margin);
        if abstain {
            continue;
        }
        let predicted_positive = score >= threshold;
        match (sample.label, predicted_positive) {
            (0, false) => matrix.true_negative += 1,
            (0, true) => matrix.false_positive += 1,
            (1, false) => matrix.false_negative += 1,
            (1, true) => matrix.true_positive += 1,
            _ => unreachable!(),
        }
    }
    let evaluated_count =
        matrix.true_negative + matrix.false_positive + matrix.false_negative + matrix.true_positive;
    let abstained_count = samples.len() - evaluated_count;
    let count = samples.len();
    let negative_count = count - positive_count;
    let sensitivity = ratio(
        matrix.true_positive,
        matrix.true_positive + matrix.false_negative,
    );
    let specificity = ratio(
        matrix.true_negative,
        matrix.true_negative + matrix.false_positive,
    );
    let precision_positive = ratio(
        matrix.true_positive,
        matrix.true_positive + matrix.false_positive,
    );
    let precision_negative = ratio(
        matrix.true_negative,
        matrix.true_negative + matrix.false_negative,
    );
    Ok(SetMetrics {
        count,
        positive_count,
        negative_count,
        evaluated_count,
        abstained_count,
        coverage: ratio(evaluated_count, count),
        abstention_rate: ratio(abstained_count, count),
        confusion_matrix: matrix,
        sensitivity,
        specificity,
        precision: precision_positive,
        precision_positive,
        precision_negative,
        f1_positive: f1(precision_positive, sensitivity),
        f1_negative: f1(precision_negative, specificity),
    })
}

pub(crate) fn select_threshold(
    artifact: &ModelArtifact,
    samples: &[Sample],
) -> Result<f64, TrainError> {
    if samples.is_empty() {
        return Err(TrainError::InvalidDataset("valid vacío".into()));
    }
    let mut candidates = vec![0.5];
    for sample in samples {
        candidates.push(artifact.predict(&sample.features)?.score);
    }
    candidates.sort_by(f64::total_cmp);
    candidates.dedup_by(|left, right| (*left - *right).abs() < f64::EPSILON);
    let mut best = (0.5_f64, -1.0_f64);
    for candidate in candidates {
        let metrics = evaluate_set(artifact, samples, candidate, None)?;
        if metrics.f1_positive > best.1
            || ((metrics.f1_positive - best.1).abs() < f64::EPSILON
                && (candidate - 0.5).abs() < (best.0 - 0.5).abs())
        {
            best = (candidate, metrics.f1_positive);
        }
    }
    Ok(best.0)
}

fn ratio(numerator: usize, denominator: usize) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        numerator as f64 / denominator as f64
    }
}

fn f1(precision: f64, recall: f64) -> f64 {
    if precision + recall == 0.0 {
        0.0
    } else {
        2.0 * precision * recall / (precision + recall)
    }
}
