use crate::{SignalError, ValidationConfig};

pub fn validate_signal(signal: &[f32], fs_hz: f32) -> Result<(), SignalError> {
    validate_signal_with_config(signal, fs_hz, &ValidationConfig::default())
}

pub fn validate_signal_with_config(
    signal: &[f32],
    fs_hz: f32,
    config: &ValidationConfig,
) -> Result<(), SignalError> {
    if config.min_samples == 0
        || !config.max_sampling_frequency_hz.is_finite()
        || config.max_sampling_frequency_hz <= 0.0
    {
        return Err(SignalError::InvalidConfiguration(
            "min_samples y max_sampling_frequency_hz deben ser válidos",
        ));
    }
    validate_sampling_frequency(fs_hz, config.max_sampling_frequency_hz)?;
    if signal.is_empty() {
        return Err(SignalError::EmptySignal);
    }
    if signal.len() < config.min_samples {
        return Err(SignalError::SignalTooShort {
            actual: signal.len(),
            minimum: config.min_samples,
        });
    }
    for (index, sample) in signal.iter().enumerate() {
        if !sample.is_finite() {
            return Err(SignalError::NonFiniteSample { index });
        }
    }
    Ok(())
}

pub(crate) fn validate_sampling_frequency(fs_hz: f32, maximum_hz: f32) -> Result<(), SignalError> {
    if !fs_hz.is_finite() || fs_hz <= 0.0 || fs_hz > maximum_hz {
        return Err(SignalError::InvalidSamplingFrequency);
    }
    Ok(())
}

pub(crate) fn seconds_to_samples(seconds: f32, fs_hz: f32) -> Result<usize, SignalError> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return Err(SignalError::InvalidConfiguration(
            "las duraciones deben ser finitas y positivas",
        ));
    }
    let samples = (seconds * fs_hz).ceil();
    if !samples.is_finite() || samples > usize::MAX as f32 {
        return Err(SignalError::InvalidConfiguration(
            "ventana demasiado grande",
        ));
    }
    Ok(samples.max(1.0) as usize)
}
