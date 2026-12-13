use crate::config::QualityConfig;
use crate::error::SignalError;
use crate::types::QualityReport;
use crate::validation::validate_signal;

pub fn assess_quality(
    signal: &[f32],
    fs_hz: f32,
    r_peaks: &[usize],
    config: &QualityConfig,
) -> Result<QualityReport, SignalError> {
    validate_signal(signal, fs_hz)?;
    if !config.noise_ratio_for_zero_score.is_finite()
        || config.noise_ratio_for_zero_score <= 0.0
        || !config.minimum_score_for_analysis.is_finite()
        || !(0.0..=1.0).contains(&config.minimum_score_for_analysis)
        || config.minimum_r_peaks == 0
    {
        return Err(SignalError::InvalidConfiguration(
            "parámetros de calidad fuera de rango",
        ));
    }
    if r_peaks.iter().any(|peak| *peak >= signal.len())
        || r_peaks.windows(2).any(|pair| pair[0] >= pair[1])
    {
        return Err(SignalError::InvalidPeakSequence);
    }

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
    let fit_for_analysis = enough_peaks && score >= config.minimum_score_for_analysis;
    let reason = format!(
        "Score de ingeniería {score:.3}: relación de ruido diferencial {noise_ratio:.3}, {} picos R.",
        r_peaks.len()
    );
    let abstain_reason = (!fit_for_analysis).then(|| {
        if !enough_peaks {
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
        score,
        noise_ratio: Some(noise_ratio),
        fit_for_analysis,
        reason,
        abstain_reason,
    })
}

fn abstention(reason: &str) -> QualityReport {
    QualityReport {
        score: 0.0,
        noise_ratio: None,
        fit_for_analysis: false,
        reason: reason.to_owned(),
        abstain_reason: Some(reason.to_owned()),
    }
}
