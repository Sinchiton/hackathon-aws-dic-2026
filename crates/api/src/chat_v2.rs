use serde::Serialize;
use vitalgraph_aws_adapter::ChatOutput;

use super::conversation::{self, Conversation};
use super::protocol::{ChatResponse, SuggestedAction};
use super::token::TokenPayload;

#[derive(Serialize)]
struct Usage {
    input_tokens: u32,
    output_tokens: u32,
    latency_ms: u64,
}

#[derive(Serialize)]
pub(super) struct Response {
    message_id: String,
    analysis_id: String,
    conversation_id: String,
    conversation_token: String,
    origin: &'static str,
    status: &'static str,
    answer: String,
    evidence_ids: Vec<String>,
    source_ids: Vec<String>,
    limitations: Vec<String>,
    suggested_actions: Vec<SuggestedAction>,
    usage: Usage,
}

pub(super) fn make_response(
    key: &[u8],
    mut conversation: Conversation,
    question: String,
    response: ChatResponse,
    status: &'static str,
    output: Option<&ChatOutput>,
    latency_ms: u64,
) -> Option<Response> {
    let conversation_token = conversation.append(key, question, response.answer.clone())?;
    Some(Response {
        message_id: conversation::new_id(&conversation.id),
        analysis_id: conversation.analysis_id().to_owned(),
        conversation_id: conversation.id,
        conversation_token,
        origin: response.origin,
        status,
        answer: response.answer,
        evidence_ids: response.evidence_ids,
        source_ids: response.source_ids,
        limitations: response.limitations,
        suggested_actions: response.actions,
        usage: Usage {
            input_tokens: output.map_or(0, |result| result.input_tokens),
            output_tokens: output.map_or(0, |result| result.output_tokens),
            latency_ms,
        },
    })
}

pub(super) fn deterministic(analysis: &TokenPayload, refused: bool) -> ChatResponse {
    let answer = if refused {
        "Puedo explicar las mediciones y las limitaciones registradas. Este análisis no permite confirmar un diagnóstico ni indicar un tratamiento."
    } else {
        "El análisis se abstuvo. La señal no reúne los criterios de calidad o de información necesarios para interpretar el resultado. Se recomienda revisar la calidad del registro con una persona cualificada."
    };
    ChatResponse {
        origin: "deterministic",
        answer: answer.into(),
        evidence_ids: analysis.facts.recommendation.evidence_ids.clone(),
        source_ids: Vec::new(),
        limitations: analysis.facts.recommendation.caveats.clone(),
        suggested_action: None,
        actions: Vec::new(),
    }
}
