//! Contratos agnósticos de examen y evidencia de VitalGraph.

mod abstention;
mod contribution;
mod evidence;
mod exam;
mod locator;
mod observation;
mod prediction;
mod quality;
mod recommendation;
mod source;
mod validation;

pub use abstention::{abstain, AbstainReason, Abstention};
pub use contribution::Contribution;
pub use evidence::{Direction, EvidenceItem, EvidenceScope};
pub use exam::{Exam, ModalityMetadata};
pub use locator::Locator;
pub use observation::{Observation, ObservationValue};
pub use prediction::{Prediction, ScoreKind};
pub use quality::Quality;
pub use recommendation::{Recommendation, RecommendationAction};
pub use source::{Source, SourceKind};
pub use validation::{validate_references, ReferenceValidationError};
