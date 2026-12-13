use crate::EvidenceReport;
use vitalgraph_core::{AbstainReason, RecommendationAction};

pub trait Narrator {
    fn narrate(&self, facts: &EvidenceReport) -> String;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TemplateNarrator;

impl Narrator for TemplateNarrator {
    fn narrate(&self, facts: &EvidenceReport) -> String {
        let prediction = match &facts.prediction {
            Some(prediction) => format!(
                "El modelo {} produjo score {:.4} ({:?}, no calibrado) para {}.",
                prediction.model_id, prediction.score, prediction.score_kind, prediction.target
            ),
            None => format!(
                "No se generó predicción; abstención por {}.",
                abstention_label(facts.abstain_reason)
            ),
        };
        format!(
            "Caso {}: calidad de señal {:.3}. {} Recomendación {:?}. {}",
            facts.case_id,
            facts.quality_score,
            prediction,
            facts.recommendation.action,
            caveat_for(facts.recommendation.action)
        )
    }
}

fn abstention_label(reason: Option<AbstainReason>) -> &'static str {
    match reason {
        Some(AbstainReason::Noise) => "ruido o calidad no apta",
        Some(AbstainReason::MissingVariables) => "variables faltantes",
        Some(AbstainReason::OutOfDomain) => "fuera de dominio",
        Some(AbstainReason::Error) => "error",
        None => "razón no informada",
    }
}

fn caveat_for(action: RecommendationAction) -> &'static str {
    match action {
        RecommendationAction::REACQUIRE_FOR_REVIEW => "No se interpretó el trazado como sano.",
        RecommendationAction::REVIEW => {
            "Patrón marcado para revisión humana; no es un diagnóstico."
        }
        RecommendationAction::INDETERMINATE => "Resultado indeterminado; requiere revisión humana.",
        RecommendationAction::ROUTINE_REVIEW => {
            "No detectado no equivale a sano; requiere revisión humana."
        }
    }
}
