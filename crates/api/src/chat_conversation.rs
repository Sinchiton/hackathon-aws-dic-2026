use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use vitalgraph_aws_adapter::ChatTurn;

use super::token::{self, TokenError, TokenPayload};

const DOMAIN: &str = "conversation-v1";
pub(super) const MAX_BYTES: usize = 6 * 1024;
const MAX_TURNS: usize = 2;
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Conversation {
    pub(super) id: String,
    case_id: String,
    analysis_binding: String,
    issued_at: u64,
    expires_at: u64,
    pub(super) turns: Vec<ChatTurn>,
}

impl Conversation {
    pub(super) fn analysis_id(&self) -> &str {
        &self.case_id
    }

    pub(super) fn from_request(
        key: &[u8],
        encoded: Option<&str>,
        analysis: &TokenPayload,
        now: u64,
    ) -> Result<Self, TokenError> {
        let facts = serde_json::to_vec(&(
            &analysis.schema_version,
            &analysis.modality,
            &analysis.facts,
        ))
        .map_err(|_| TokenError::Invalid)?;
        let analysis_binding = format!("{:x}", Sha256::digest(facts));
        let Some(encoded) = encoded else {
            return Ok(Self {
                id: new_id(&analysis.case_id),
                case_id: analysis.case_id.clone(),
                analysis_binding,
                issued_at: now,
                expires_at: analysis.expires_at,
                turns: Vec::new(),
            });
        };
        let mut conversation: Self = token::open(DOMAIN, encoded, key, MAX_BYTES)?;
        if conversation.case_id != analysis.case_id
            || conversation.analysis_binding != analysis_binding
            || conversation.turns.len() > MAX_TURNS
            || conversation.expires_at <= conversation.issued_at
            || conversation.issued_at > now
        {
            return Err(TokenError::Invalid);
        }
        if now >= conversation.expires_at {
            return Err(TokenError::Expired);
        }
        conversation.expires_at = conversation.expires_at.min(analysis.expires_at);
        Ok(conversation)
    }

    pub(super) fn append(
        &mut self,
        key: &[u8],
        question: String,
        answer: String,
    ) -> Option<String> {
        self.turns.push(ChatTurn { question, answer });
        if self.turns.len() > MAX_TURNS {
            self.turns.remove(0);
        }
        loop {
            let signed = token::seal(DOMAIN, self, key)?;
            if signed.len() <= MAX_BYTES {
                return Some(signed);
            }
            // Evict whole pairs rather than changing a question or fabricating a summary.
            if self.turns.is_empty() {
                return None;
            }
            self.turns.remove(0);
        }
    }
}

/// Presentation identifier only. Access comes from verification of the signed payload.
pub(super) fn new_id(namespace: &str) -> String {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let digest = Sha256::digest(format!("{namespace}/{}:{sequence}", time.as_nanos()));
    digest[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
