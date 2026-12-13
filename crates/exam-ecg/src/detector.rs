use crate::config::DetectionConfig;
use crate::error::SignalError;
use crate::validation::{seconds_to_samples, validate_signal};

pub fn detect_r_peaks(signal: &[f32], fs_hz: f32) -> Result<Vec<usize>, SignalError> {
    detect_r_peaks_with_config(signal, fs_hz, &DetectionConfig::default())
}

pub fn detect_r_peaks_with_config(
    signal: &[f32],
    fs_hz: f32,
    config: &DetectionConfig,
) -> Result<Vec<usize>, SignalError> {
    validate_signal(signal, fs_hz)?;
    detect_r_peaks_validated(signal, fs_hz, config)
}

pub(crate) fn detect_r_peaks_validated(
    signal: &[f32],
    fs_hz: f32,
    config: &DetectionConfig,
) -> Result<Vec<usize>, SignalError> {
    validate_config(config)?;

    let short_window = ((fs_hz / (2.0 * config.band_high_hz)).round() as usize).max(1);
    let long_window = ((fs_hz / (2.0 * config.band_low_hz)).round() as usize).max(short_window + 1);
    let integration_window = seconds_to_samples(config.integration_window_seconds, fs_hz)?;
    let refractory = seconds_to_samples(config.refractory_period_seconds, fs_hz)?;
    let search_radius = seconds_to_samples(config.original_search_radius_seconds, fs_hz)?;

    let short = moving_average(signal, short_window);
    let long = moving_average(signal, long_window);
    let band: Vec<f32> = short
        .iter()
        .zip(long.iter())
        .map(|(short_value, long_value)| short_value - long_value)
        .collect();
    let mut derivative = vec![0.0; band.len()];
    for index in 1..band.len() {
        derivative[index] = band[index] - band[index - 1];
    }
    let squared: Vec<f32> = derivative.iter().map(|value| value * value).collect();
    let integrated = moving_average(&squared, integration_window);
    let mean = integrated.iter().sum::<f32>() / integrated.len() as f32;
    let maximum = integrated.iter().copied().fold(0.0_f32, f32::max);
    let threshold = mean + config.threshold_fraction * (maximum - mean);
    if !threshold.is_finite() || maximum <= mean {
        return Ok(Vec::new());
    }

    let mut candidates = Vec::new();
    for index in 1..integrated.len() {
        let right = integrated
            .get(index + 1)
            .copied()
            .unwrap_or(integrated[index]);
        if integrated[index] >= threshold
            && integrated[index] >= integrated[index - 1]
            && (index + 1 == integrated.len() || integrated[index] > right)
        {
            candidates.push(index);
        }
    }

    let mut filtered = Vec::new();
    for candidate in candidates {
        if let Some(last) = filtered.last_mut() {
            if candidate - *last < refractory {
                if integrated[candidate] > integrated[*last] {
                    *last = candidate;
                }
                continue;
            }
        }
        filtered.push(candidate);
    }

    let mut peaks = Vec::with_capacity(filtered.len());
    for candidate in filtered {
        let start = candidate.saturating_sub(search_radius);
        let end = (candidate + search_radius).min(signal.len() - 1);
        let peak = (start..=end)
            .max_by(|left, right| signal[*left].abs().total_cmp(&signal[*right].abs()))
            .unwrap_or(candidate);
        if peaks
            .last()
            .is_none_or(|previous| peak.saturating_sub(*previous) >= refractory)
        {
            peaks.push(peak);
        }
    }
    Ok(peaks)
}

fn validate_config(config: &DetectionConfig) -> Result<(), SignalError> {
    let finite_positive = [
        config.band_low_hz,
        config.band_high_hz,
        config.integration_window_seconds,
        config.refractory_period_seconds,
        config.original_search_radius_seconds,
    ]
    .iter()
    .all(|value| value.is_finite() && *value > 0.0);
    if !finite_positive
        || config.band_low_hz >= config.band_high_hz
        || !config.threshold_fraction.is_finite()
        || !(0.0..=1.0).contains(&config.threshold_fraction)
    {
        return Err(SignalError::InvalidConfiguration(
            "parámetros del detector fuera de rango",
        ));
    }
    Ok(())
}

fn moving_average(values: &[f32], window: usize) -> Vec<f32> {
    let mut result = Vec::with_capacity(values.len());
    let mut sum = 0.0;
    for (index, value) in values.iter().enumerate() {
        sum += value;
        if index >= window {
            sum -= values[index - window];
        }
        result.push(sum / (index + 1).min(window) as f32);
    }
    result
}
