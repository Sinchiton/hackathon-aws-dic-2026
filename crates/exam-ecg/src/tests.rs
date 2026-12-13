use super::*;

fn pulse_train(intervals: &[usize], length: usize) -> Vec<f32> {
    let mut signal = vec![0.0; length];
    let mut center = 80;
    for interval in intervals {
        for offset in -8..=8 {
            let index = (center as isize + offset) as usize;
            if index < signal.len() {
                signal[index] += 1.0 - offset.unsigned_abs() as f32 / 9.0;
            }
        }
        center += interval;
    }
    signal
}

fn noisy(signal: &mut [f32]) {
    let mut state = 0x1234_5678_u32;
    for sample in signal {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let unit = (state >> 8) as f32 / 16_777_216.0;
        *sample += (unit - 0.5) * 0.12;
    }
}

#[test]
fn detects_regular_pulses_at_original_indices() {
    let signal = pulse_train(&[100, 100, 100, 100], 520);
    let peaks = detect_r_peaks(&signal, 100.0).expect("synthetic signal is valid");
    assert_eq!(peaks.len(), 4);
    for (peak, expected) in peaks.iter().zip([80, 180, 280, 380]) {
        assert!((*peak as isize - expected).unsigned_abs() <= 2);
    }
}

#[test]
fn detects_irregular_pulses_and_calculates_features() {
    let signal = pulse_train(&[90, 110, 80, 120], 500);
    let peaks = detect_r_peaks(&signal, 100.0).expect("synthetic signal is valid");
    assert_eq!(peaks.len(), 4);
    let rr = calculate_rr_intervals(&peaks, 100.0).expect("peaks are ordered");
    assert_eq!(rr[0].samples, 90);
    assert_eq!(rr[0].seconds, 0.9);
    let features = calculate_features(&rr, &FeatureConfig::default()).expect("valid features");
    assert!(features.mean_frequency_hz.is_some());
    assert!(features.sdnn_seconds.is_some());
    assert!(features.rmssd_seconds.is_some());
    assert!(features.coefficient_of_variation.is_some());
    assert!(features.pnn50.is_some());
}

#[test]
fn noisy_signal_has_bounded_quality_and_analyzable_output() {
    let mut signal = pulse_train(&[100, 100, 100, 100], 520);
    noisy(&mut signal);
    let result =
        analyze(&signal, 100.0, &AnalysisConfig::default()).expect("valid synthetic signal");
    assert!((0.0..=1.0).contains(&result.quality.score));
    assert!(result.quality.noise_ratio.is_some());
    assert!(!result.quality.reason.is_empty());
}

#[test]
fn empty_and_invalid_sampling_rate_are_rejected() {
    assert_eq!(validate_signal(&[], 100.0), Err(SignalError::EmptySignal));
    let signal = vec![0.0; 32];
    assert_eq!(
        validate_signal(&signal, 0.0),
        Err(SignalError::InvalidSamplingFrequency)
    );
    assert_eq!(
        validate_signal(&signal, f32::NAN),
        Err(SignalError::InvalidSamplingFrequency)
    );
    let mut non_finite = signal.clone();
    non_finite[4] = f32::INFINITY;
    assert_eq!(
        validate_signal(&non_finite, 100.0),
        Err(SignalError::NonFiniteSample { index: 4 })
    );
}

#[test]
fn missing_measurements_remain_none() {
    let features = calculate_features(&[], &FeatureConfig::default()).expect("empty RR is valid");
    assert_eq!(features.mean_rr_seconds, None);
    assert_eq!(features.sdnn_seconds, None);
    let quality = assess_quality(&[0.0; 32], 100.0, &[], &QualityConfig::default())
        .expect("constant signal is valid but not fit");
    assert_eq!(quality.score, 0.0);
    assert!(!quality.fit_for_analysis);
    assert!(quality.abstain_reason.is_some());
}
