use std::fmt;

/// Fallos de entrada o de configuración; no contienen datos de la señal.
#[derive(Clone, Debug, PartialEq)]
pub enum SignalError {
    EmptySignal,
    SignalTooShort { actual: usize, minimum: usize },
    InvalidSamplingFrequency,
    NonFiniteSample { index: usize },
    InvalidConfiguration(&'static str),
    InvalidPeakSequence,
}

impl fmt::Display for SignalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySignal => write!(formatter, "la señal está vacía"),
            Self::SignalTooShort { actual, minimum } => {
                write!(
                    formatter,
                    "la señal tiene {actual} muestras; mínimo {minimum}"
                )
            }
            Self::InvalidSamplingFrequency => {
                write!(
                    formatter,
                    "la frecuencia de muestreo debe ser finita y positiva"
                )
            }
            Self::NonFiniteSample { index } => {
                write!(formatter, "la muestra {index} no es finita")
            }
            Self::InvalidConfiguration(message) => {
                write!(formatter, "configuración inválida: {message}")
            }
            Self::InvalidPeakSequence => {
                write!(formatter, "los picos deben estar ordenados y no repetirse")
            }
        }
    }
}

impl std::error::Error for SignalError {}
