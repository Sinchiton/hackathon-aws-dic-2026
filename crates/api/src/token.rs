use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use vitalgraph_core::{
    AbstainReason, Contribution, Direction, EvidenceScope, ObservationValue, Quality,
    RecommendationAction, ScoreKind,
};

use crate::response::CaseResponse;

pub(super) const TOKEN_TTL_SECS: u64 = 15 * 60;
pub(super) const MAX_TOKEN_BYTES: usize = 12 * 1024;

type HmacSha256 = Hmac<Sha256>;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TokenPayload {
    pub(super) case_id: String,
    #[serde(default)]
    pub(super) schema_version: Option<String>,
    #[serde(default)]
    pub(super) modality: Option<String>,
    pub(super) issued_at: u64,
    pub(super) expires_at: u64,
    pub(super) facts: TokenFacts,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TokenFacts {
    pub(super) evidence: Vec<EvidenceFact>,
    pub(super) quality: Vec<QualityFact>,
    pub(super) abstention: Option<AbstainReason>,
    pub(super) recommendation: RecommendationFact,
    pub(super) sources: Vec<SourceFact>,
    pub(super) model: ModelLimits,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct EvidenceFact {
    pub(super) id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) scope: Option<EvidenceScope>,
    pub(super) observation_id: Option<String>,
    pub(super) claim: String,
    pub(super) direction: Direction,
    pub(super) contribution: Option<Contribution>,
    pub(super) observation: Option<ObservationFact>,
    pub(super) source_ids: Vec<String>,
    pub(super) limitations: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ObservationFact {
    pub(super) id: String,
    pub(super) value: ObservationValue,
    pub(super) unit: String,
    pub(super) quality: Quality,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct QualityFact {
    pub(super) observation_id: String,
    pub(super) quality: Quality,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RecommendationFact {
    pub(super) action: RecommendationAction,
    pub(super) evidence_ids: Vec<String>,
    pub(super) caveats: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceFact {
    pub(super) id: String,
    pub(super) title: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ModelLimits {
    pub(super) model_id: Option<String>,
    pub(super) model_version: Option<String>,
    pub(super) target: Option<String>,
    pub(super) score_kind: Option<ScoreKind>,
    pub(super) limitations: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum TokenError {
    Invalid,
    Expired,
}

#[derive(Clone, Debug)]
pub(super) struct VerifiedToken {
    pub(super) payload: TokenPayload,
}

pub(super) fn issue(key: &[u8], response: &CaseResponse) -> Option<String> {
    let now = unix_now()?;
    issue_at(key, response, now, now.checked_add(TOKEN_TTL_SECS)?)
}

fn issue_at(
    key: &[u8],
    response: &CaseResponse,
    issued_at: u64,
    expires_at: u64,
) -> Option<String> {
    let payload = TokenPayload {
        case_id: response.case_id.clone(),
        schema_version: Some(response.exam.schema_version.clone()),
        modality: Some(response.exam.modality.name.clone()),
        issued_at,
        expires_at,
        facts: facts_from_response(response),
    };
    let token = seal("v1", &payload, key)?;
    (token.len() <= MAX_TOKEN_BYTES).then_some(token)
}

pub(super) fn verify(token: &str, key: &[u8], now: u64) -> Result<VerifiedToken, TokenError> {
    let payload: TokenPayload = open("v1", token, key, MAX_TOKEN_BYTES)?;
    if payload.expires_at <= payload.issued_at {
        return Err(TokenError::Invalid);
    }
    if now >= payload.expires_at {
        return Err(TokenError::Expired);
    }
    Ok(VerifiedToken { payload })
}

pub(super) fn open<T: serde::de::DeserializeOwned>(
    domain: &str,
    token: &str,
    key: &[u8],
    max_bytes: usize,
) -> Result<T, TokenError> {
    if token.len() > max_bytes {
        return Err(TokenError::Invalid);
    }
    let mut parts = token.split('.');
    let (version, payload_b64, signature_b64) = match (parts.next(), parts.next(), parts.next()) {
        (Some(version), Some(payload), Some(signature)) if parts.next().is_none() => {
            (version, payload, signature)
        }
        _ => return Err(TokenError::Invalid),
    };
    if version != domain || payload_b64.is_empty() || signature_b64.is_empty() {
        return Err(TokenError::Invalid);
    }
    let signature = URL_SAFE_NO_PAD
        .decode(signature_b64)
        .map_err(|_| TokenError::Invalid)?;
    let mut mac = HmacSha256::new_from_slice(key).map_err(|_| TokenError::Invalid)?;
    mac.update(domain.as_bytes());
    mac.update(b".");
    mac.update(payload_b64.as_bytes());
    mac.verify_slice(&signature)
        .map_err(|_| TokenError::Invalid)?;
    let payload = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| TokenError::Invalid)?;
    serde_json::from_slice(&payload).map_err(|_| TokenError::Invalid)
}

pub(super) fn seal(domain: &str, payload: &impl Serialize, key: &[u8]) -> Option<String> {
    let payload_bytes = serde_json::to_vec(payload).ok()?;
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_bytes);
    let mut mac = HmacSha256::new_from_slice(key).ok()?;
    mac.update(domain.as_bytes());
    mac.update(b".");
    mac.update(payload_b64.as_bytes());
    let signature_b64 = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    Some(format!("{domain}.{payload_b64}.{signature_b64}"))
}

fn facts_from_response(response: &CaseResponse) -> TokenFacts {
    let evidence = response
        .evidence
        .iter()
        .map(|item| EvidenceFact {
            id: item.id.clone(),
            scope: item.scope,
            observation_id: item.observation_id.clone(),
            claim: item.claim.clone(),
            direction: item.direction,
            contribution: item.contribution.clone(),
            observation: item.observation_id.as_ref().and_then(|id| {
                response
                    .observations
                    .iter()
                    .find(|observation| &observation.id == id)
                    .map(|observation| ObservationFact {
                        id: observation.id.clone(),
                        value: observation.value.clone(),
                        unit: observation.unit.clone(),
                        quality: observation.quality,
                    })
            }),
            source_ids: item.source_ids.clone(),
            limitations: item.limitations.clone(),
        })
        .collect();
    let quality = response
        .observations
        .iter()
        .map(|observation| QualityFact {
            observation_id: observation.id.clone(),
            quality: observation.quality,
        })
        .collect();
    let prediction = response.prediction.as_ref();
    TokenFacts {
        evidence,
        quality,
        abstention: response.abstain_reason,
        recommendation: RecommendationFact {
            action: response.recommendation.action,
            evidence_ids: response.recommendation.evidence_ids.clone(),
            caveats: response.recommendation.caveats.clone(),
        },
        sources: response
            .sources
            .iter()
            .map(|source| SourceFact {
                id: source.id.clone(),
                title: source.title.clone(),
            })
            .collect(),
        model: ModelLimits {
            model_id: prediction.map(|item| item.model_id.clone()),
            model_version: prediction.map(|item| item.model_version.clone()),
            target: prediction.map(|item| item.target.clone()),
            score_kind: prediction.map(|item| item.score_kind),
            limitations: vec![
                "El score del modelo no es una probabilidad calibrada.".into(),
                "La evidencia no constituye diagnóstico ni tratamiento.".into(),
                "La interpretación requiere revisión humana.".into(),
            ],
        },
    }
}

fn unix_now() -> Option<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs())
}

#[cfg(test)]
pub(super) fn issue_at_for_test(
    key: &[u8],
    response: &CaseResponse,
    issued_at: u64,
    expires_at: u64,
) -> Option<String> {
    issue_at(key, response, issued_at, expires_at)
}
