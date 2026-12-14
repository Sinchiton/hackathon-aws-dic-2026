use crate::config::QualityConfig;
use crate::error::SignalError;
use crate::integrity::calculate_integrity_metrics;
use crate::metrics::calculate_rr_intervals;
use crate::types::{QualityReport, RrInterval};
use crate::validation::validate_signal;

pub fn assess_quality(
    signal: &[f32],
    fs_hz: f32,
    r_peaks: &[usize],
    config: &QualityConfig,
) -> Result<QualityReport, SignalError> {
    validate_signal(signal, fs_hz)?;
    validate_quality_config(config)?;
    validate_peaks(signal, r_peaks)?;
    let rr_intervals = calculate_rr_intervals(r_peaks, fs_hz)?;
    assess_quality_with_rr(signal, fs_hz, r_peaks, &rr_intervals, config)
}

pub(crate) fn assess_quality_with_rr(
    signal: &[f32],
    fs_hz: f32,
    r_peaks: &[usize],
    rr_intervals: &[RrInterval],
    config: &QualityConfig,
) -> Result<QualityReport, SignalError> {
    validate_signal(signal, fs_hz)?;
    validate_quality_config(config)?;
    validate_peaks(signal, r_peaks)?;
    let integrity = calculate_integrity_metrics(
        signal,
        fs_hz,
        r_peaks,
        rr_intervals,
        config.rr_min_seconds,
        config.rr_max_seconds,
        config.local_energy_window_seconds,
    )?;

    let average = signal.iter().map(|sample| *sample as f64).sum::<f64>() / signal.len() as f64;
    let signal_rms = (signal
        .iter()
        .map(|sample| (*sample as f64 - average).powi(2))
        .sum::<f64>()
        / signal.len() as f64)
        .sqrt();
    if signal_rms <= f64::EPSILON {
        return Ok(abstention(
            "La señal no tiene variación medible; no se puede estimar ruido ni RR.",
        ));
    }

    let difference_rms = (signal
        .windows(2)
        .map(|pair| (pair[1] as f64 - pair[0] as f64).powi(2))
        .sum::<f64>()
        / (signal.len() - 1) as f64
        / 2.0)
        .sqrt();
    let noise_ratio_value = difference_rms / signal_rms;
    let noise_ratio = noise_ratio_value.min(f32::MAX as f64) as f32;
    let noise_score = (1.0 - noise_ratio / config.noise_ratio_for_zero_score).clamp(0.0, 1.0);
    let peak_score = (r_peaks.len() as f32 / config.minimum_r_peaks as f32).min(1.0);
    let score = noise_score.min(peak_score);
    let enough_peaks = r_peaks.len() >= config.minimum_r_peaks;
    let integrity_invalid = rr_intervals.len() < config.minimum_rr_intervals
        || integrity.peak_density_per_second < config.minimum_peak_density_per_second
        || integrity
            .first_20_peak_fraction
            .is_some_and(|value| value > config.maximum_edge_peak_fraction)
        || integrity
            .last_20_peak_fraction
            .is_some_and(|value| value > config.maximum_edge_peak_fraction)
        || integrity
            .rr_out_of_range_fraction
            .is_some_and(|value| value > config.maximum_rr_out_of_range_fraction)
        || integrity
            .local_energy_ratio
            .is_some_and(|value| value > config.maximum_local_energy_ratio);
    let noise_signal_invalid = noise_ratio >= config.noise_ratio_for_zero_score;
    let insufficient_beats = integrity_invalid && !noise_signal_invalid;
    let fit_for_analysis =
        !insufficient_beats && enough_peaks && score >= config.minimum_score_for_analysis;
    let reason = if insufficient_beats {
        format!(
            "Abstención de integridad: las features RR no son válidas; {} picos R, {} intervalos RR, densidad {:.3} picos/s.",
            r_peaks.len(),
            rr_intervals.len(),
            integrity.peak_density_per_second
        )
    } else {
        format!(
            "Score de ingeniería {score:.3}: relación de ruido diferencial {noise_ratio:.3}, {} picos R.",
            r_peaks.len()
        )
    };
    let abstain_reason = (!fit_for_analysis).then(|| {
        if insufficient_beats {
            reason.clone()
        } else if !enough_peaks {
            format!(
                "Abstención: se requieren al menos {} picos R y se localizaron {}.",
                config.minimum_r_peaks,
                r_peaks.len()
            )
        } else {
            format!(
                "Abstención: el score de ingeniería {:.3} está debajo de {:.3}; revisar la señal.",
                score, config.minimum_score_for_analysis
            )
        }
    });
    Ok(QualityReport {
        score: if insufficient_beats { 0.0 } else { score },
        noise_ratio: Some(noise_ratio),
        fit_for_analysis,
        reason,
        abstain_reason,
        insufficient_beats,
        integrity,
    })
}

fn validate_quality_config(config: &QualityConfig) -> Result<(), SignalError> {
    if !config.noise_ratio_for_zero_score.is_finite()
        || config.noise_ratio_for_zero_score <= 0.0
        || !config.minimum_score_for_analysis.is_finite()
        || !(0.0..=1.0).contains(&config.minimum_score_for_analysis)
        || config.minimum_r_peaks == 0
        || config.minimum_rr_intervals == 0
        || !config.minimum_peak_density_per_second.is_finite()
        || config.minimum_peak_density_per_second < 0.0
        || !config.maximum_edge_peak_fraction.is_finite()
        || !(0.0..=1.0).contains(&config.maximum_edge_peak_fraction)
        || !config.rr_min_seconds.is_finite()
        || !config.rr_max_seconds.is_finite()
        || config.rr_min_seconds <= 0.0
        || config.rr_max_seconds <= config.rr_min_seconds
        || !config.maximum_rr_out_of_range_fraction.is_finite()
        || !(0.0..=1.0).contains(&config.maximum_rr_out_of_range_fraction)
        || !config.local_energy_window_seconds.is_finite()
        || config.local_energy_window_seconds <= 0.0
        || !config.maximum_local_energy_ratio.is_finite()
        || config.maximum_local_energy_ratio < 1.0
    {
        return Err(SignalError::InvalidConfiguration(
            "parámetros de calidad fuera de rango",
        ));
    }
    Ok(())
}

fn validate_peaks(signal: &[f32], r_peaks: &[usize]) -> Result<(), SignalError> {
    if r_peaks.iter().any(|peak| *peak >= signal.len())
        || r_peaks.windows(2).any(|pair| pair[0] >= pair[1])
    {
        return Err(SignalError::InvalidPeakSequence);
    }
    Ok(())
}

fn abstention(reason: &str) -> QualityReport {
    QualityReport {
        score: 0.0,
        noise_ratio: None,
        fit_for_analysis: false,
        reason: reason.to_owned(),
        abstain_reason: Some(reason.to_owned()),
        insufficient_beats: false,
        integrity: Default::default(),
    }
}
