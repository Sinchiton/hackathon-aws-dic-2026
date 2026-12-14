use std::future::Future;
use std::time::Duration;

use aws_config::meta::region::RegionProviderChain;
use aws_config::{BehaviorVersion, Region};
use aws_sdk_bedrockruntime::types::{
    ContentBlock, ConversationRole, InferenceConfiguration, Message,
};
use aws_sdk_bedrockruntime::Client;
use vitalgraph_evidence::{EvidenceReport, NarrationOrigin, Narrator, TemplateNarrator};

use crate::AdapterError;

pub const DEFAULT_MAX_TOKENS: u32 = 300;
const MAX_OUTPUT_CHARS: usize = 2_000;
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(3);

/// Narrador Bedrock síncrono, con límite de tokens, timeout y fallback local.
///
/// `Narrator` es síncrono, mientras que el SDK de Bedrock es asíncrono. La API
/// se ejecuta en Tokio multi-thread, por eso la frontera usa
/// `block_in_place` + `Handle::block_on`; así no bloquea el worker que ejecuta
/// la futura mientras espera la llamada acotada por timeout.
#[derive(Clone)]
pub struct BedrockNarrator {
    client: Client,
    model_id: String,
    max_tokens: u32,
    timeout: Duration,
}

impl BedrockNarrator {
    pub fn new(
        client: Client,
        model_id: impl Into<String>,
        max_tokens: u32,
    ) -> Result<Self, AdapterError> {
        let model_id = model_id.into().trim().to_owned();
        if model_id.is_empty() {
            return Err(AdapterError::InvalidConfiguration);
        }
        Ok(Self {
            client,
            model_id,
            max_tokens: bounded_max_tokens(max_tokens),
            timeout: DEFAULT_TIMEOUT,
        })
    }

    pub fn from_env(model_id: impl Into<String>, max_tokens: u32) -> Result<Self, AdapterError> {
        let region = std::env::var("AWS_REGION")
            .ok()
            .map(Region::new)
            .map(RegionProviderChain::first_try);
        let model_id = model_id.into();
        run_async(async move {
            let mut loader = aws_config::defaults(BehaviorVersion::latest());
            if let Some(region) = region {
                loader = loader.region(region.or_default_provider());
            }
            let config = loader.load().await;
            Self::new(Client::new(&config), model_id, max_tokens)
        })
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    async fn generate(&self, prompt: String) -> Result<String, ()> {
        let message = Message::builder()
            .role(ConversationRole::User)
            .content(ContentBlock::Text(prompt))
            .build()
            .map_err(|_| ())?;
        let inference = InferenceConfiguration::builder()
            .max_tokens(self.max_tokens as i32)
            .temperature(0.1)
            .build();
        let response = tokio::time::timeout(
            self.timeout,
            self.client
                .converse()
                .model_id(&self.model_id)
                .messages(message)
                .inference_config(inference)
                .send(),
        )
        .await
        .map_err(|_| ())?
        .map_err(|_| ())?;
        let output = response.output().ok_or(())?;
        let message = output.as_message().map_err(|_| ())?;
        let text = message
            .content()
            .iter()
            .filter_map(|block| block.as_text().ok())
            .fold(String::new(), |mut output, part| {
                output.push_str(part);
                output
            });
        if text.trim().is_empty() {
            Err(())
        } else {
            Ok(text)
        }
    }
}

impl Narrator for BedrockNarrator {
    fn narrate(&self, facts: &EvidenceReport) -> String {
        self.narrate_with_origin(facts).0
    }

    fn narrate_with_origin(&self, facts: &EvidenceReport) -> (String, NarrationOrigin) {
        let prompt = evidence_prompt(facts);
        let generated = run_async(self.generate(prompt));
        match generated.ok().and_then(|text| sanitize_narrative(&text)) {
            Some(text) => (text, NarrationOrigin::Bedrock),
            None => (TemplateNarrator.narrate(facts), NarrationOrigin::Template),
        }
    }
}

fn bounded_max_tokens(max_tokens: u32) -> u32 {
    if max_tokens == 0 {
        DEFAULT_MAX_TOKENS
    } else {
        max_tokens.min(DEFAULT_MAX_TOKENS)
    }
}

fn evidence_prompt(report: &EvidenceReport) -> String {
    let score = report
        .prediction
        .as_ref()
        .map(|prediction| {
            format!(
                "score={:.6}; score_kind={:?}",
                prediction.score, prediction.score_kind
            )
        })
        .unwrap_or_else(|| "score=none; abstention=true".into());
    let mut prompt = format!(
        "Instrucción: redacta una explicación breve únicamente con los hechos siguientes. No diagnostiques, no recomiendes tratamientos y no inventes hechos, fuentes ni mediciones. Si faltan datos, dilo.\nHechos:\n{}\nquality_score={:.6}\nquality_reason={}\nevidence:\n",
        score, report.quality_score, report.quality_reason
    );
    for item in &report.evidence {
        let direction = match item.direction {
            vitalgraph_core::Direction::Support => "support",
            vitalgraph_core::Direction::Against => "against",
            vitalgraph_core::Direction::Uncertain => "uncertain",
        };
        prompt.push_str(&format!(
            "id={}; direction={}; claim={}; method={}; limitations={:?}; contribution={:?}\n",
            item.id, direction, item.claim, item.method, item.limitations, item.contribution
        ));
    }
    prompt
}

fn sanitize_narrative(text: &str) -> Option<String> {
    let normalized = text.to_lowercase();
    if text.contains('<')
        || text.contains('>')
        || ["diagnos", "diagnóst", "tratamient", "treatment"]
            .iter()
            .any(|term| normalized.contains(term))
    {
        return None;
    }
    let clean: String = text.chars().take(MAX_OUTPUT_CHARS).collect();
    (!clean.trim().is_empty()).then_some(clean)
}

fn run_async<F>(future: F) -> F::Output
where
    F: Future,
{
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        tokio::task::block_in_place(|| handle.block_on(future))
    } else {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("runtime AWS disponible")
            .block_on(future)
    }
}

#[cfg(test)]
mod tests {
    use super::sanitize_narrative;

    #[test]
    fn rejects_diagnosis_and_html_from_untrusted_output() {
        assert!(sanitize_narrative("diagnóstico confirmado").is_none());
        assert!(sanitize_narrative("<b>hecho</b>").is_none());
        assert_eq!(
            sanitize_narrative("Hechos revisables"),
            Some("Hechos revisables".into())
        );
    }
}
