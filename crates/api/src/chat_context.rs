use std::collections::BTreeSet;

use serde_json::{json, Value};
use vitalgraph_core::EvidenceScope;

use super::token::TokenPayload;

pub(super) fn verified_context(analysis: &TokenPayload, focus: Option<&str>) -> Value {
    let facts = &analysis.facts;
    let evidence: Vec<_> = facts.evidence.iter()
        .filter(|item| item.contribution.is_some() || focus == Some(item.id.as_str()))
        .map(|item| json!({
        "id": item.id,
        "claim": item.contribution.as_ref()
            .map(|contribution| measurement_name(&contribution.feature))
            .unwrap_or("Evaluación de calidad e integridad de la señal"),
        "scope": item.scope,
        "direction": item.direction,
        "observation_quality": item.observation.as_ref().map(|observation| observation.quality),
    })).collect();
    let limitations: BTreeSet<_> = facts
        .model
        .limitations
        .iter()
        .chain(
            facts
                .evidence
                .iter()
                .flat_map(|item| item.limitations.iter()),
        )
        .collect();
    json!({
        "analysis": {
            "schema_version": analysis.schema_version,
            "modality": analysis.modality,
            "abstention": facts.abstention,
            "recommendation": facts.recommendation,
            "model_id": facts.model.model_id,
            "score_kind": facts.model.score_kind,
            "evidence": evidence,
            "quality_gate": facts.evidence.iter()
                .find(|item| item.scope == Some(EvidenceScope::Quality))
                .and_then(|item| item.observation.as_ref().map(|observation| observation.quality)),
            "limitations": limitations,
        },
        "selection": {"focus_evidence_id": focus},
        "scientific": {
            "content_reviewed": [],
            "reference_ids": facts.sources.iter()
                .filter(|source| facts.evidence.iter().any(|item| item.source_ids.contains(&source.id)))
                .map(|source| &source.id).collect::<Vec<_>>(),
        },
    })
}

fn measurement_name(feature: &str) -> &'static str {
    match feature {
        "mean_rr_seconds" => "Promedio de los intervalos entre latidos",
        "sdnn_seconds" => "Dispersión global de los intervalos entre latidos",
        "rmssd_seconds" => "Variación entre intervalos consecutivos",
        "coefficient_of_variation" => "Variación relativa de los intervalos",
        "pnn50" => "Proporción de intervalos con diferencias respecto del siguiente",
        _ => "Medición del análisis",
    }
}
