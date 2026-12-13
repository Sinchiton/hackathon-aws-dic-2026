use vitalgraph_model::ModelArtifact;

use crate::{
    class_metrics::{record_for_group, should_abstain},
    metrics::{ClassificationMetrics, ConfusionMatrix, ScoredSample, ThresholdMetrics},
    ClassRecord, Sample, TrainError,
};

pub(crate) fn select_threshold(
    artifact: &ModelArtifact,
    samples: &[Sample],
) -> Result<f64, TrainError> {
    select_threshold_from_scored(score_samples(artifact, samples)?)
}

pub(crate) fn select_threshold_with_annotations(
    artifact: &ModelArtifact,
    samples: &[Sample],
    records: &[ClassRecord],
) -> Result<f64, TrainError> {
    let eligible = samples
        .iter()
        .filter(|sample| !should_abstain(record_for_group(records, &sample.group_id)))
        .cloned()
        .collect::<Vec<_>>();
    select_threshold(artifact, &eligible)
}

fn select_threshold_from_scored(mut scored: Vec<ScoredSample>) -> Result<f64, TrainError> {
    if scored.is_empty() {
        return Err(TrainError::InvalidDataset(
            "valid vacío o no analizable".into(),
        ));
    }
    let baseline = confusion_at_threshold(&scored, 0.5);
    let mut best = (0.5, positive_f1(&baseline));
    scored.sort_unstable_by(|left, right| right.score.total_cmp(&left.score));
    let mut matrix = ConfusionMatrix {
        true_negative: scored.iter().filter(|sample| sample.label == 0).count(),
        false_negative: scored.iter().filter(|sample| sample.label == 1).count(),
        ..ConfusionMatrix::default()
    };
    let mut index = 0;
    while index < scored.len() {
        let candidate = scored[index].score;
        while index < scored.len() && scored[index].score == candidate {
            if scored[index].label == 1 {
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

pub(crate) fn threshold_curve(
    artifact: &ModelArtifact,
    samples: &[Sample],
) -> Result<Vec<ThresholdMetrics>, TrainError> {
    let scored = score_samples(artifact, samples)?;
    Ok((0..=20)
        .map(|index| {
            let threshold = index as f64 / 20.0;
            let matrix = confusion_at_threshold(&scored, threshold);
            ThresholdMetrics {
                threshold,
                sensitivity: ratio(
                    matrix.true_positive,
                    matrix.true_positive + matrix.false_negative,
                ),
                specificity: ratio(
                    matrix.true_negative,
                    matrix.true_negative + matrix.false_positive,
                ),
            }
        })
        .collect())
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

pub(crate) fn add_prediction(matrix: &mut ConfusionMatrix, label: u8, predicted_positive: bool) {
    match (label, predicted_positive) {
        (0, false) => matrix.true_negative += 1,
        (0, true) => matrix.false_positive += 1,
        (1, false) => matrix.false_negative += 1,
        (1, true) => matrix.true_positive += 1,
        _ => unreachable!(),
    }
}

pub(crate) fn classification_metrics(
    matrix: ConfusionMatrix,
    area: Option<f64>,
) -> ClassificationMetrics {
    let sensitivity = ratio(
        matrix.true_positive,
        matrix.true_positive + matrix.false_negative,
    );
    let specificity = ratio(
        matrix.true_negative,
        matrix.true_negative + matrix.false_positive,
    );
    let precision = ratio(
        matrix.true_positive,
        matrix.true_positive + matrix.false_positive,
    );
    ClassificationMetrics {
        confusion_matrix: matrix,
        sensitivity,
        specificity,
        precision,
        f1: f1(precision, sensitivity),
        auc: area,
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

fn f1(precision: Option<f64>, recall: Option<f64>) -> Option<f64> {
    let (precision, recall) = precision.zip(recall)?;
    let denominator = precision + recall;
    (denominator != 0.0).then_some(2.0 * precision * recall / denominator)
}

pub(crate) fn rate(numerator: usize, denominator: usize) -> f64 {
    ratio(numerator, denominator).unwrap_or(0.0)
}

pub(crate) fn auc(samples: &[ScoredSample]) -> Option<f64> {
    let positives = samples.iter().filter(|sample| sample.label == 1).count();
    let negatives = samples.len().saturating_sub(positives);
    if positives == 0 || negatives == 0 {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable_by(|left, right| left.score.total_cmp(&right.score));
    let mut positive_rank_sum = 0.0;
    let mut start = 0;
    while start < sorted.len() {
        let mut end = start + 1;
        while end < sorted.len() && sorted[end].score == sorted[start].score {
            end += 1;
        }
        let average_rank = (start as f64 + 1.0 + end as f64) / 2.0;
        positive_rank_sum += sorted[start..end]
            .iter()
            .filter(|sample| sample.label == 1)
            .count() as f64
            * average_rank;
        start = end;
    }
    Some(
        (positive_rank_sum - positives as f64 * (positives as f64 + 1.0) / 2.0)
            / (positives as f64 * negatives as f64),
    )
}
