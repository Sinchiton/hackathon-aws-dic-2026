use crate::config::FeatureConfig;
use crate::error::SignalError;
use crate::types::{EcgFeatures, RrInterval};
use crate::validation::validate_sampling_frequency;

pub fn calculate_rr_intervals(
    r_peaks: &[usize],
    fs_hz: f32,
) -> Result<Vec<RrInterval>, SignalError> {
    validate_sampling_frequency(fs_hz, f32::MAX)?;
    if r_peaks.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(SignalError::InvalidPeakSequence);
    }
    Ok(r_peaks
        .windows(2)
        .map(|pair| {
            let samples = pair[1] - pair[0];
            RrInterval {
                start_sample: pair[0],
                end_sample: pair[1],
                samples,
                seconds: samples as f32 / fs_hz,
            }
        })
        .collect())
}

pub fn calculate_features(
    rr_intervals: &[RrInterval],
    config: &FeatureConfig,
) -> Result<EcgFeatures, SignalError> {
    if !config.pnn50_threshold_seconds.is_finite() || config.pnn50_threshold_seconds < 0.0 {
        return Err(SignalError::InvalidConfiguration(
            "pnn50_threshold_seconds debe ser finito y no negativo",
        ));
    }
    if rr_intervals.is_empty() {
        return Ok(EcgFeatures::default());
    }
    if rr_intervals.iter().any(|interval| {
        interval.start_sample >= interval.end_sample
            || interval.samples == 0
            || !interval.seconds.is_finite()
            || interval.seconds <= 0.0
    }) {
        return Err(SignalError::InvalidConfiguration(
            "los intervalos RR deben contener mediciones positivas y finitas",
        ));
    }

    let mean_rr_samples = mean(rr_intervals.iter().map(|interval| interval.samples as f32));
    let mean_rr_seconds = mean(rr_intervals.iter().map(|interval| interval.seconds));
    let mean_frequency_hz = (mean_rr_seconds > 0.0).then(|| 1.0 / mean_rr_seconds);

    let (sdnn_seconds, rmssd_seconds, coefficient_of_variation, pnn50) = if rr_intervals.len() < 2 {
        (None, None, None, None)
    } else {
        let values: Vec<f32> = rr_intervals
            .iter()
            .map(|interval| interval.seconds)
            .collect();
        let average = mean(values.iter().copied());
        let variance = values
            .iter()
            .map(|value| (value - average).powi(2))
            .sum::<f32>()
            / (values.len() - 1) as f32;
        let differences: Vec<f32> = values.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let rms_difference = (differences.iter().map(|value| value * value).sum::<f32>()
            / differences.len() as f32)
            .sqrt();
        let pnn50 = differences
            .iter()
            .filter(|difference| difference.abs() > config.pnn50_threshold_seconds)
            .count() as f32
            / differences.len() as f32;
        let coefficient = (average > 0.0).then(|| variance.sqrt() / average);
        (
            Some(variance.sqrt()),
            Some(rms_difference),
            coefficient,
            Some(pnn50),
        )
    };

    Ok(EcgFeatures {
        mean_frequency_hz,
        mean_rr_samples: Some(mean_rr_samples),
        mean_rr_seconds: Some(mean_rr_seconds),
        sdnn_seconds,
        rmssd_seconds,
        coefficient_of_variation,
        pnn50,
    })
}

fn mean(values: impl Iterator<Item = f32>) -> f32 {
    let (sum, count) = values.fold((0.0, 0_usize), |(sum, count), value| {
        (sum + value, count + 1)
    });
    sum / count as f32
}
