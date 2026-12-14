use crate::config::AnalysisConfig;
use crate::detector::detect_r_peaks_validated;
use crate::error::SignalError;
use crate::metrics::{calculate_features, calculate_rr_intervals};
use crate::quality::assess_quality_with_rr;
use crate::types::EcgAnalysis;
use crate::validation::validate_signal_with_config;

pub fn analyze(
    signal: &[f32],
    fs_hz: f32,
    config: &AnalysisConfig,
) -> Result<EcgAnalysis, SignalError> {
    validate_signal_with_config(signal, fs_hz, &config.validation)?;
    let r_peaks = detect_r_peaks_validated(signal, fs_hz, &config.detection)?;
    let rr_intervals = calculate_rr_intervals(&r_peaks, fs_hz)?;
    let features = calculate_features(&rr_intervals, &config.features)?;
    let quality = assess_quality_with_rr(signal, fs_hz, &r_peaks, &rr_intervals, &config.quality)?;
    Ok(EcgAnalysis {
        r_peaks,
        rr_intervals,
        features,
        quality,
    })
}
