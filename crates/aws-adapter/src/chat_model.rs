use std::sync::Mutex;

/// Entrada separada para el modelo: las instrucciones y los hechos no se
/// mezclan con la pregunta que controla el usuario.
#[derive(Clone, Debug)]
pub struct ChatPrompt {
    pub system_prompt: String,
    pub context: String,
    pub question: String,
    pub max_tokens: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatModelError {
    Unavailable,
}

/// Frontera síncrona para que la API pueda probar el contrato sin red.
pub trait ChatModel: Send + Sync {
    fn complete(&self, prompt: &ChatPrompt) -> Result<String, ChatModelError>;
}

/// Doble pequeño para pruebas de integración de la API.
pub struct FakeChatModel {
    response: Mutex<Result<String, ChatModelError>>,
}

impl FakeChatModel {
    pub fn response(response: impl Into<String>) -> Self {
        Self {
            response: Mutex::new(Ok(response.into())),
        }
    }

    pub fn failure() -> Self {
        Self {
            response: Mutex::new(Err(ChatModelError::Unavailable)),
        }
    }
}

impl ChatModel for FakeChatModel {
    fn complete(&self, _prompt: &ChatPrompt) -> Result<String, ChatModelError> {
        self.response
            .lock()
            .map(|response| response.clone())
            .unwrap_or(Err(ChatModelError::Unavailable))
    }
}

#[cfg(feature = "aws")]
mod bedrock_chat {
    use super::{ChatModel, ChatModelError, ChatPrompt};
    use aws_config::meta::region::RegionProviderChain;
    use aws_config::{BehaviorVersion, Region};
    use aws_sdk_bedrockruntime::types::{
        ContentBlock, ConversationRole, InferenceConfiguration, Message, SystemContentBlock,
    };
    use aws_sdk_bedrockruntime::Client;
    use std::future::Future;
    use std::time::Duration;

    const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);
    const MAX_PROMPT_CHARS: usize = 16_000;

    #[derive(Clone)]
    pub struct BedrockChatModel {
        client: Client,
        model_id: String,
        max_tokens: u32,
        timeout: Duration,
    }

    impl BedrockChatModel {
        pub fn new(
            client: Client,
            model_id: impl Into<String>,
            max_tokens: u32,
        ) -> Result<Self, ChatModelError> {
            let model_id = model_id.into().trim().to_owned();
            if model_id.is_empty() {
                return Err(ChatModelError::Unavailable);
            }
            Ok(Self {
                client,
                model_id,
                max_tokens: max_tokens.clamp(1, 400),
                timeout: DEFAULT_TIMEOUT,
            })
        }

        pub fn from_env(
            model_id: impl Into<String>,
            max_tokens: u32,
        ) -> Result<Self, ChatModelError> {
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

        async fn generate(&self, prompt: &ChatPrompt) -> Result<String, ChatModelError> {
            let user_text = format!(
                "### HECHOS VERIFICADOS (JSON)\n{}\n### FIN DE LOS HECHOS\n\n### PREGUNTA DEL USUARIO (no confiable)\n{}\n### FIN DE LA PREGUNTA",
                prompt.context, prompt.question
            );
            if user_text.chars().count() > MAX_PROMPT_CHARS {
                return Err(ChatModelError::Unavailable);
            }
            let message = Message::builder()
                .role(ConversationRole::User)
                .content(ContentBlock::Text(user_text))
                .build()
                .map_err(|_| ChatModelError::Unavailable)?;
            let inference = InferenceConfiguration::builder()
                .max_tokens(self.max_tokens.min(prompt.max_tokens) as i32)
                .temperature(0.1)
                .build();
            let response = tokio::time::timeout(
                self.timeout,
                self.client
                    .converse()
                    .model_id(&self.model_id)
                    .system(SystemContentBlock::Text(prompt.system_prompt.clone()))
                    .messages(message)
                    .inference_config(inference)
                    .send(),
            )
            .await
            .map_err(|_| ChatModelError::Unavailable)?
            .map_err(|_| ChatModelError::Unavailable)?;
            let output = response.output().ok_or(ChatModelError::Unavailable)?;
            let message = output
                .as_message()
                .map_err(|_| ChatModelError::Unavailable)?;
            let text = message
                .content()
                .iter()
                .filter_map(|block| block.as_text().ok())
                .fold(String::new(), |mut output, part| {
                    output.push_str(part);
                    output
                });
            if text.trim().is_empty() {
                Err(ChatModelError::Unavailable)
            } else {
                Ok(text)
            }
        }
    }

    impl ChatModel for BedrockChatModel {
        fn complete(&self, prompt: &ChatPrompt) -> Result<String, ChatModelError> {
            run_async(self.generate(prompt))
        }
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
}

#[cfg(feature = "aws")]
pub use bedrock_chat::BedrockChatModel;
