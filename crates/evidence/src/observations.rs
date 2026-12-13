use vitalgraph_core::{Locator, Observation, ObservationValue, Quality};
use vitalgraph_exam_ecg::{EcgAnalysis, EcgFeatures};

pub(crate) fn build_observations(
    analysis: &EcgAnalysis,
    signal_len: usize,
    fs_hz: f32,
    channel: &str,
) -> Vec<Observation> {
    let quality = quality_for(analysis);
    let mut observations = Vec::new();
    for (index, peak) in analysis.r_peaks.iter().copied().enumerate() {
        observations.push(Observation {
            id: format!("obs-r-{}", index),
            code: "r_peak".into(),
            value: ObservationValue::Number(peak as f64),
            unit: "sample".into(),
            reference_range: None,
            quality,
            locator: signal_locator(channel, peak, peak, fs_hz),
        });
    }
    for (index, interval) in analysis.rr_intervals.iter().enumerate() {
        observations.push(Observation {
            id: format!("obs-rr-{}", index),
            code: "rr_interval".into(),
            value: ObservationValue::Number(interval.seconds as f64),
            unit: "s".into(),
            reference_range: None,
            quality,
            locator: signal_locator(channel, interval.start_sample, interval.end_sample, fs_hz),
        });
    }
    let (start, end) = analysis_span(analysis, signal_len);
    observations.push(Observation {
        id: "obs-quality".into(),
        code: "signal_quality_score".into(),
        value: ObservationValue::Number(analysis.quality.score as f64),
        unit: "engineering_score".into(),
        reference_range: None,
        quality,
        locator: signal_locator(channel, 0, signal_len.saturating_sub(1), fs_hz),
    });
    for (index, name) in feature_names().iter().enumerate() {
        if let Some((value, unit)) = feature_value(&analysis.features, name) {
            observations.push(Observation {
                id: format!("obs-feature-{}", index),
                code: (*name).into(),
                value: ObservationValue::Number(value as f64),
                unit: unit.into(),
                reference_range: None,
                quality,
                locator: signal_locator(channel, start, end, fs_hz),
            });
        }
    }
    observations
}

pub(crate) fn feature_values(features: &EcgFeatures, order: &[String]) -> Result<Vec<f64>, String> {
    order
        .iter()
        .map(|name| {
            feature_value(features, name)
                .map(|(value, _)| value as f64)
                .ok_or_else(|| name.clone())
        })
        .collect()
}

pub(crate) fn feature_locator(analysis: &EcgAnalysis, fs_hz: f32, channel: &str) -> Locator {
    let (start, end) = analysis_span(analysis, 0);
    signal_locator(channel, start, end, fs_hz)
}

fn feature_names() -> [&'static str; 7] {
    [
        "mean_frequency_hz",
        "mean_rr_samples",
        "mean_rr_seconds",
        "sdnn_seconds",
        "rmssd_seconds",
        "coefficient_of_variation",
        "pnn50",
    ]
}

fn feature_value(features: &EcgFeatures, name: &str) -> Option<(f32, &'static str)> {
    match name {
        "mean_frequency_hz" => features.mean_frequency_hz.map(|v| (v, "Hz")),
        "mean_rr_samples" => features.mean_rr_samples.map(|v| (v, "sample")),
        "mean_rr_seconds" => features.mean_rr_seconds.map(|v| (v, "s")),
        "sdnn_seconds" => features.sdnn_seconds.map(|v| (v, "s")),
        "rmssd_seconds" => features.rmssd_seconds.map(|v| (v, "s")),
        "coefficient_of_variation" => features.coefficient_of_variation.map(|v| (v, "ratio")),
        "pnn50" => features.pnn50.map(|v| (v, "ratio")),
        _ => None,
    }
}

fn analysis_span(analysis: &EcgAnalysis, fallback_end: usize) -> (usize, usize) {
    match (analysis.rr_intervals.first(), analysis.rr_intervals.last()) {
        (Some(first), Some(last)) => (first.start_sample, last.end_sample),
        _ => match (analysis.r_peaks.first(), analysis.r_peaks.last()) {
            (Some(first), Some(last)) => (*first, *last),
            _ => (0, fallback_end.saturating_sub(1)),
        },
    }
}

fn signal_locator(channel: &str, start: usize, end: usize, fs_hz: f32) -> Locator {
    Locator::Signal {
        channel: channel.into(),
        start_sample: start,
        end_sample: end,
        sampling_hz: fs_hz as f64,
    }
}

fn quality_for(analysis: &EcgAnalysis) -> Quality {
    if analysis.quality.fit_for_analysis {
        Quality::Good
    } else if analysis.quality.score > 0.0 {
        Quality::Limited
    } else {
        Quality::Poor
    }
}
