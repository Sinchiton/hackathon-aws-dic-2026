use crate::{error::SignalError, types::RrInterval, validation::validate_sampling_frequency};

/// Mediciones de integridad de las detecciones, no una interpretación clínica.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntegrityMetrics {
    pub n_peaks: usize,
    pub duration_seconds: f32,
    pub peak_density_per_second: f32,
    pub peak_span_seconds: Option<f32>,
    pub first_20_peak_fraction: Option<f32>,
    pub last_20_peak_fraction: Option<f32>,
    pub rr_min_seconds: Option<f32>,
    pub rr_max_seconds: Option<f32>,
    pub rr_median_seconds: Option<f32>,
    pub rr_out_of_range_fraction: Option<f32>,
    pub local_energy_ratio: Option<f32>,
}

pub(crate) fn calculate_integrity_metrics(
    signal: &[f32],
    fs_hz: f32,
    r_peaks: &[usize],
    rr_intervals: &[RrInterval],
    rr_min_seconds: f32,
    rr_max_seconds: f32,
    energy_window_seconds: f32,
) -> Result<IntegrityMetrics, SignalError> {
    validate_sampling_frequency(fs_hz, f32::MAX)?;
    if !rr_min_seconds.is_finite()
        || !rr_max_seconds.is_finite()
        || rr_min_seconds <= 0.0
        || rr_max_seconds <= rr_min_seconds
        || !energy_window_seconds.is_finite()
        || energy_window_seconds <= 0.0
    {
        return Err(SignalError::InvalidConfiguration(
            "rangos de integridad fuera de rango",
        ));
    }
    let duration_seconds = signal.len() as f32 / fs_hz;
    let peak_density_per_second = r_peaks.len() as f32 / duration_seconds;
    let peak_span_seconds = r_peaks
        .first()
        .zip(r_peaks.last())
        .map(|(first, last)| last.saturating_sub(*first) as f32 / fs_hz);
    let (first_20_peak_fraction, last_20_peak_fraction) = if r_peaks.is_empty() {
        (None, None)
    } else {
        let first_limit = signal.len() as f32 * 0.20;
        let last_limit = signal.len() as f32 * 0.80;
        let first = r_peaks
            .iter()
            .filter(|peak| (**peak as f32) < first_limit)
            .count();
        let last = r_peaks
            .iter()
            .filter(|peak| (**peak as f32) >= last_limit)
            .count();
        (
            Some(first as f32 / r_peaks.len() as f32),
            Some(last as f32 / r_peaks.len() as f32),
        )
    };

    let mut rr_values: Vec<f32> = rr_intervals
        .iter()
        .map(|interval| interval.seconds)
        .collect();
    rr_values.sort_by(|left, right| left.total_cmp(right));
    let rr_min = rr_values.first().copied();
    let rr_max = rr_values.last().copied();
    let rr_median = rr_values.get(rr_values.len() / 2).copied().map(|upper| {
        if rr_values.len().is_multiple_of(2) {
            (rr_values[rr_values.len() / 2 - 1] + upper) / 2.0
        } else {
            upper
        }
    });
    let rr_out_of_range_fraction = (!rr_values.is_empty()).then(|| {
        rr_values
            .iter()
            .filter(|value| **value < rr_min_seconds || **value > rr_max_seconds)
            .count() as f32
            / rr_values.len() as f32
    });

    let local_energy_ratio = local_energy_ratio(signal, fs_hz, energy_window_seconds);
    Ok(IntegrityMetrics {
        n_peaks: r_peaks.len(),
        duration_seconds,
        peak_density_per_second,
        peak_span_seconds,
        first_20_peak_fraction,
        last_20_peak_fraction,
        rr_min_seconds: rr_min,
        rr_max_seconds: rr_max,
        rr_median_seconds: rr_median,
        rr_out_of_range_fraction,
        local_energy_ratio,
    })
}

fn local_energy_ratio(signal: &[f32], fs_hz: f32, window_seconds: f32) -> Option<f32> {
    let window = (window_seconds * fs_hz).round().max(2.0) as usize;
    let energies: Vec<f32> = signal
        .chunks(window)
        .filter_map(|chunk| {
            let differences = chunk.windows(2);
            let count = differences.len();
            (count > 0).then(|| {
                differences
                    .map(|pair| (pair[1] - pair[0]).powi(2))
                    .sum::<f32>()
                    / count as f32
            })
        })
        .filter(|energy| energy.is_finite())
        .collect();
    if energies.is_empty() {
        return None;
    }
    let mut ordered = energies.clone();
    ordered.sort_by(|left, right| left.total_cmp(right));
    let median = ordered[ordered.len() / 2];
    let maximum = energies.into_iter().fold(0.0, f32::max);
    if median <= f32::EPSILON {
        Some(if maximum <= f32::EPSILON {
            1.0
        } else {
            f32::MAX
        })
    } else {
        Some(maximum / median)
    }
}
