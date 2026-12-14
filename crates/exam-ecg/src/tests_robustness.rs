use super::*;

const FS_HZ: f32 = 100.0;
const EXPECTED_PEAKS: [usize; 10] = [100, 200, 300, 400, 500, 600, 700, 800, 900, 1000];

fn regular_pulse_train() -> Vec<f32> {
    let mut signal = vec![0.0; 1_200];
    for center in EXPECTED_PEAKS {
        for offset in -8..=8 {
            let index = (center as isize + offset) as usize;
            signal[index] += 1.0 - offset.unsigned_abs() as f32 / 9.0;
        }
    }
    signal
}

fn rr_summary(peaks: &[usize]) -> (Option<f32>, Option<f32>, Option<f32>) {
    let rr = calculate_rr_intervals(peaks, FS_HZ).expect("detected peaks are ordered");
    let features = calculate_features(&rr, &FeatureConfig::default()).expect("RR is valid");
    (
        features.mean_rr_seconds,
        features.sdnn_seconds,
        features.pnn50,
    )
}

fn localized_noise(signal: &mut [f32]) {
    let mut state = 0x9e37_79b9_u32;
    for sample in &mut signal[550..650] {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let unit = (state >> 8) as f32 / 16_777_216.0;
        *sample += (unit - 0.5) * 2.0;
    }
}

#[test]
fn inverted_signal_preserves_r_peak_indices_and_rr_features() {
    let signal = regular_pulse_train();
    let inverted: Vec<f32> = signal.iter().map(|sample| -*sample).collect();
    let peaks = detect_r_peaks(&signal, FS_HZ).expect("synthetic signal is valid");
    let inverted_peaks = detect_r_peaks(&inverted, FS_HZ).expect("synthetic signal is valid");

    assert_eq!(peaks.len(), EXPECTED_PEAKS.len());
    assert_eq!(inverted_peaks.len(), peaks.len());
    for (peak, inverted_peak) in peaks.iter().zip(inverted_peaks) {
        assert!((*peak as isize - inverted_peak as isize).unsigned_abs() <= 2);
    }
    assert_eq!(
        rr_summary(&peaks),
        rr_summary(&detect_r_peaks(&inverted, FS_HZ).unwrap())
    );
}

#[test]
fn local_spike_masks_regular_peaks_known_limitation() {
    let mut signal = regular_pulse_train();
    for sample in &mut signal[570..631] {
        *sample += 8.0;
    }
    let peaks = detect_r_peaks(&signal, FS_HZ).expect("synthetic signal is valid");
    let summary = rr_summary(&peaks);

    assert_eq!(peaks, [600, 630]);
    assert_eq!(summary, (Some(0.3), None, None));
}

#[test]
fn localized_noise_creates_known_false_peak_limitation() {
    let mut signal = regular_pulse_train();
    localized_noise(&mut signal);
    let peaks = detect_r_peaks(&signal, FS_HZ).expect("synthetic signal is valid");
    let summary = rr_summary(&peaks);

    assert_eq!(peaks, [600, 634]);
    assert_eq!(summary, (Some(0.34), None, None));
}

#[test]
fn slow_baseline_drift_distorts_r_peaks_known_limitation() {
    let mut signal = regular_pulse_train();
    for (index, sample) in signal.iter_mut().enumerate() {
        let phase = index as f32 / 1_200.0 * std::f32::consts::TAU;
        *sample += 0.8 * phase.sin();
    }
    let peaks = detect_r_peaks(&signal, FS_HZ).expect("synthetic signal is valid");

    assert_eq!(peaks, [100, 200, 300, 400, 500, 600, 700, 836, 909, 1009]);
    assert_eq!(
        rr_summary(&peaks),
        (Some(1.01), Some(0.15874508), Some(0.375))
    );
}
