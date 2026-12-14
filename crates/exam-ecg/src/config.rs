/// Reglas básicas de entrada. Los defaults son valores de ingeniería, no clínicos.
#[derive(Clone, Debug)]
pub struct ValidationConfig {
    /// Cantidad mínima para que un análisis tenga contexto temporal.
    pub min_samples: usize,
    /// Límite defensivo para evitar configuraciones de memoria inesperadas.
    pub max_sampling_frequency_hz: f32,
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            min_samples: 32,
            max_sampling_frequency_hz: 2_000.0,
        }
    }
}

/// Parámetros del detector Pan-Tompkins simplificado.
#[derive(Clone, Debug)]
pub struct DetectionConfig {
    /// Borde inferior del pasa-banda aproximado, en Hz.
    pub band_low_hz: f32,
    /// Borde superior del pasa-banda aproximado, en Hz.
    pub band_high_hz: f32,
    /// Ventana de integración de energía, en segundos.
    pub integration_window_seconds: f32,
    /// Fracción del rango entre media y máximo para el umbral adaptativo.
    pub threshold_fraction: f32,
    /// Tiempo refractario entre candidatos, en segundos.
    pub refractory_period_seconds: f32,
    /// Radio para volver del candidato filtrado al índice de la señal original.
    pub original_search_radius_seconds: f32,
}

impl Default for DetectionConfig {
    fn default() -> Self {
        Self {
            band_low_hz: 5.0,
            band_high_hz: 15.0,
            integration_window_seconds: 0.15,
            threshold_fraction: 0.35,
            refractory_period_seconds: 0.20,
            original_search_radius_seconds: 0.20,
        }
    }
}

/// Parámetros de features RR. El umbral pNN50 default es de ingeniería, no clínico.
#[derive(Clone, Debug)]
pub struct FeatureConfig {
    /// Diferencia RR que cuenta para pNN50, en segundos.
    pub pnn50_threshold_seconds: f32,
}

impl Default for FeatureConfig {
    fn default() -> Self {
        Self {
            pnn50_threshold_seconds: 0.05,
        }
    }
}

/// Parámetros de la evaluación de calidad. Los defaults son de ingeniería, no clínicos.
#[derive(Clone, Debug)]
pub struct QualityConfig {
    /// Relación ruido diferencial/señal que lleva el componente de ruido a cero.
    pub noise_ratio_for_zero_score: f32,
    /// Score mínimo para no marcar abstención por calidad.
    pub minimum_score_for_analysis: f32,
    /// Cantidad mínima de picos para considerar que existe una medida RR.
    pub minimum_r_peaks: usize,
    /// Cantidad mínima de intervalos RR para habilitar las features.
    /// Valor de ingeniería, no clínico.
    pub minimum_rr_intervals: usize,
    /// Densidad mínima de picos por segundo. Valor de ingeniería, no clínico.
    pub minimum_peak_density_per_second: f32,
    /// Fracción máxima de picos permitida en cualquiera de los bordes.
    /// Valor de ingeniería, no clínico.
    pub maximum_edge_peak_fraction: f32,
    /// Límite inferior de coherencia RR en segundos. Valor de ingeniería, no clínico.
    pub rr_min_seconds: f32,
    /// Límite superior de coherencia RR en segundos. Valor de ingeniería, no clínico.
    pub rr_max_seconds: f32,
    /// Fracción máxima de intervalos RR fuera del rango. Valor de ingeniería, no clínico.
    pub maximum_rr_out_of_range_fraction: f32,
    /// Tamaño de ventana para energía localizada. Valor de ingeniería, no clínico.
    pub local_energy_window_seconds: f32,
    /// Razón máxima de energía local contra la mediana. Valor de ingeniería, no clínico.
    pub maximum_local_energy_ratio: f32,
}

impl Default for QualityConfig {
    fn default() -> Self {
        Self {
            noise_ratio_for_zero_score: 1.0,
            minimum_score_for_analysis: 0.40,
            minimum_r_peaks: 2,
            minimum_rr_intervals: 3,
            minimum_peak_density_per_second: 0.30,
            maximum_edge_peak_fraction: 0.75,
            rr_min_seconds: 0.25,
            rr_max_seconds: 2.5,
            maximum_rr_out_of_range_fraction: 0.5,
            local_energy_window_seconds: 2.0,
            maximum_local_energy_ratio: 6.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct AnalysisConfig {
    pub validation: ValidationConfig,
    pub detection: DetectionConfig,
    pub features: FeatureConfig,
    pub quality: QualityConfig,
}
