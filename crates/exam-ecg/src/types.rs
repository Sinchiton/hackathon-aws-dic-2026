#[derive(Clone, Debug, Default, PartialEq)]
pub struct EcgFeatures {
    /// Frecuencia media de los intervalos RR medidos, en Hz.
    pub mean_frequency_hz: Option<f32>,
    pub mean_rr_samples: Option<f32>,
    pub mean_rr_seconds: Option<f32>,
    /// Desviación estándar muestral de RR, en segundos.
    pub sdnn_seconds: Option<f32>,
    /// Raíz media cuadrática de diferencias RR consecutivas, en segundos.
    pub rmssd_seconds: Option<f32>,
    /// SDNN dividido por la media RR.
    pub coefficient_of_variation: Option<f32>,
    /// Fracción de diferencias RR que supera el umbral configurado.
    pub pnn50: Option<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RrInterval {
    pub start_sample: usize,
    pub end_sample: usize,
    pub samples: usize,
    pub seconds: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct QualityReport {
    pub score: f32,
    pub noise_ratio: Option<f32>,
    pub fit_for_analysis: bool,
    pub reason: String,
    pub abstain_reason: Option<String>,
    pub insufficient_beats: bool,
    pub integrity: IntegrityMetrics,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EcgAnalysis {
    /// Índices de muestra de la señal original, no del vector filtrado.
    pub r_peaks: Vec<usize>,
    pub rr_intervals: Vec<RrInterval>,
    pub features: EcgFeatures,
    pub quality: QualityReport,
}
use crate::integrity::IntegrityMetrics;
