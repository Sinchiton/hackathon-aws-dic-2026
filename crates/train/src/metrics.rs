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
    pub sensitivity: Option<f64>,
    pub specificity: Option<f64>,
    pub precision: Option<f64>,
    pub precision_positive: Option<f64>,
    pub precision_negative: Option<f64>,
    pub f1_positive: Option<f64>,
    pub f1_negative: Option<f64>,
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

#[derive(Debug, Clone, Copy)]
struct ScoredSample {
    score: f64,
    label: u8,
}

pub(crate) fn evaluate_set(
    artifact: &ModelArtifact,
    samples: &[Sample],
    threshold: f64,
    abstention_margin: Option<f64>,
) -> Result<SetMetrics, TrainError> {
    let scored = score_samples(artifact, samples)?;
    let mut matrix = ConfusionMatrix::default();
    for sample in scored {
        if abstention_margin
            .is_some_and(|margin| margin > 0.0 && (sample.score - threshold).abs() < margin)
        {
            continue;
        }
        add_prediction(&mut matrix, sample.label, sample.score >= threshold);
    }
    Ok(metrics_from_matrix(samples, matrix))
}

pub(crate) fn select_threshold(
    artifact: &ModelArtifact,
    samples: &[Sample],
) -> Result<f64, TrainError> {
    if samples.is_empty() {
        return Err(TrainError::InvalidDataset("valid vacío".into()));
    }

    // Cada score se calcula una vez. El barrido posterior mantiene la matriz
    // incrementalmente, por lo que el coste total es O(n log n).
    let mut scored = score_samples(artifact, samples)?;
    let baseline = confusion_at_threshold(&scored, 0.5);
    let mut best = (0.5, positive_f1(&baseline));

    scored.sort_unstable_by(|left, right| right.score.total_cmp(&left.score));
    let mut matrix = ConfusionMatrix {
        true_negative: samples.iter().filter(|sample| sample.label == 0).count(),
        false_negative: samples.iter().filter(|sample| sample.label == 1).count(),
        ..ConfusionMatrix::default()
    };
    let mut index = 0;
    while index < scored.len() {
        let candidate = scored[index].score;
        while index < scored.len() && scored[index].score == candidate {
            let label = scored[index].label;
            if label == 1 {
                matrix.false_negative -= 1;
                matrix.true_positive += 1;
            } else {
                matrix.true_negative -= 1;
                matrix.false_positive += 1;
            }
            index += 1;
        }
        consider_threshold(candidate, &matrix, &mut best);
    }
    Ok(best.0)
}

fn score_samples(
    artifact: &ModelArtifact,
    samples: &[Sample],
) -> Result<Vec<ScoredSample>, TrainError> {
    samples
        .iter()
        .map(|sample| {
            Ok(ScoredSample {
                score: artifact.predict(&sample.features)?.score,
                label: sample.label,
            })
        })
        .collect()
}

fn confusion_at_threshold(samples: &[ScoredSample], threshold: f64) -> ConfusionMatrix {
    let mut matrix = ConfusionMatrix::default();
    for sample in samples {
        add_prediction(&mut matrix, sample.label, sample.score >= threshold);
    }
    matrix
}

fn add_prediction(matrix: &mut ConfusionMatrix, label: u8, predicted_positive: bool) {
    match (label, predicted_positive) {
        (0, false) => matrix.true_negative += 1,
        (0, true) => matrix.false_positive += 1,
        (1, false) => matrix.false_negative += 1,
        (1, true) => matrix.true_positive += 1,
        _ => unreachable!(),
    }
}

fn consider_threshold(candidate: f64, matrix: &ConfusionMatrix, best: &mut (f64, Option<f64>)) {
    let value = positive_f1(matrix);
    let is_better = match (value, best.1) {
        (Some(value), Some(previous)) => {
            value > previous
                || ((value - previous).abs() < f64::EPSILON
                    && (candidate - 0.5).abs() < (best.0 - 0.5).abs())
        }
        (Some(_), None) => true,
        _ => false,
    };
    if is_better {
        *best = (candidate, value);
    }
}

fn metrics_from_matrix(samples: &[Sample], matrix: ConfusionMatrix) -> SetMetrics {
    let count = samples.len();
    let positive_count = samples.iter().filter(|sample| sample.label == 1).count();
    let negative_count = count - positive_count;
    let evaluated_count =
        matrix.true_negative + matrix.false_positive + matrix.false_negative + matrix.true_positive;
    let abstained_count = count - evaluated_count;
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
    SetMetrics {
        count,
        positive_count,
        negative_count,
        evaluated_count,
        abstained_count,
        coverage: rate(evaluated_count, count),
        abstention_rate: rate(abstained_count, count),
        confusion_matrix: matrix,
        sensitivity,
        specificity,
        precision: precision_positive,
        precision_positive,
        precision_negative,
        f1_positive: f1(precision_positive, sensitivity),
        f1_negative: f1(precision_negative, specificity),
    }
}

fn positive_f1(matrix: &ConfusionMatrix) -> Option<f64> {
    let precision = ratio(
        matrix.true_positive,
        matrix.true_positive + matrix.false_positive,
    );
    let sensitivity = ratio(
        matrix.true_positive,
        matrix.true_positive + matrix.false_negative,
    );
    f1(precision, sensitivity)
}

fn ratio(numerator: usize, denominator: usize) -> Option<f64> {
    (denominator != 0).then_some(numerator as f64 / denominator as f64)
}

fn rate(numerator: usize, denominator: usize) -> f64 {
    ratio(numerator, denominator).unwrap_or(0.0)
}

fn f1(precision: Option<f64>, recall: Option<f64>) -> Option<f64> {
    let (precision, recall) = precision.zip(recall)?;
    let denominator = precision + recall;
    (denominator != 0.0).then_some(2.0 * precision * recall / denominator)
}
