use std::sync::Arc;

use lambda_http::{Body, Request, Response};
use vitalgraph_evidence::Narrator;

use crate::{handler, AppState};

fn request(path: &str) -> Request {
    let mut request = Request::new(Body::Empty);
    *request.uri_mut() = path.parse().expect("URI válida");
    request
}

async fn body_text(response: Response<Body>) -> String {
    match response.into_body() {
        Body::Text(text) => text,
        Body::Binary(bytes) => String::from_utf8(bytes).expect("JSON UTF-8"),
        Body::Empty => String::new(),
        _ => String::new(),
    }
}

struct EmptyNarrator;

impl Narrator for EmptyNarrator {
    fn narrate(&self, _facts: &vitalgraph_evidence::EvidenceReport) -> String {
        String::new()
    }
}

struct UnsafeNarrator;

impl Narrator for UnsafeNarrator {
    fn narrate(&self, _facts: &vitalgraph_evidence::EvidenceReport) -> String {
        "diagnóstico confirmado".into()
    }
}

#[tokio::test]
async fn failing_narrator_uses_template_fallback() {
    let narrator: Arc<dyn Narrator + Send + Sync> = Arc::new(EmptyNarrator);
    let state = Arc::new(AppState::with_narrator(narrator).expect("local state"));
    let response = handler(request("/cases/case-regular"), state)
        .await
        .expect("response");
    let body = body_text(response).await;
    let value: serde_json::Value = serde_json::from_str(&body).expect("JSON");
    assert!(value["narrative"]
        .as_str()
        .expect("narrative")
        .contains("Medida de calidad de señal"));
    assert_eq!(value["narrative_source"], "template");
}

#[tokio::test]
async fn diagnostic_narrator_output_is_discarded() {
    let narrator: Arc<dyn Narrator + Send + Sync> = Arc::new(UnsafeNarrator);
    let state = Arc::new(AppState::with_narrator(narrator).expect("local state"));
    let response = handler(request("/cases/case-regular"), state)
        .await
        .expect("response");
    let body = body_text(response).await;
    let value: serde_json::Value = serde_json::from_str(&body).expect("JSON");
    assert_ne!(value["narrative"], "diagnóstico confirmado");
    assert!(value["narrative"]
        .as_str()
        .expect("narrative")
        .contains("Medida de calidad de señal"));
    assert_eq!(value["narrative_source"], "template");
}
