use super::*;
use lambda_http::http::Method;

fn request(method: Method, path: &str) -> Request {
    let mut request = Request::new(Body::Empty);
    *request.method_mut() = method;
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

#[tokio::test]
async fn valid_case_returns_contract_and_case_signal() {
    let state = Arc::new(AppState::local().expect("local state"));
    let response = handler(request(Method::GET, "/cases/case-irregular"), state)
        .await
        .expect("response");
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
    let body = body_text(response).await;
    let value: serde_json::Value = serde_json::from_str(&body).expect("JSON");
    assert_eq!(value["exam"]["provenance"], "synthetic_fixture");
    assert!(value["observations"].is_array());
    assert!(value["evidence"].is_array());
    assert!(value["sources"].is_array());
    assert!(value["recommendation"].is_object());
    assert!(value["narrative"].as_str().is_some());
    assert_eq!(value["disclaimer"], crate::DISCLAIMER);
    let signal = value["signal"].as_array().expect("signal array");
    assert!(!signal.is_empty());
    assert_eq!(
        value["exam"]["modality"]["sampling_hz"].as_f64(),
        Some(100.0)
    );
}

#[tokio::test]
async fn unknown_and_invalid_ids_are_the_same_generic_not_found() {
    let state = Arc::new(AppState::local().expect("local state"));
    let unknown = handler(
        request(Method::GET, "/cases/case-unknown"),
        Arc::clone(&state),
    )
    .await
    .expect("response");
    let invalid = handler(request(Method::GET, "/cases/../secret"), state)
        .await
        .expect("response");
    assert_eq!(unknown.status(), 404);
    assert_eq!(invalid.status(), 404);
    assert_eq!(body_text(unknown).await, body_text(invalid).await);
}

#[tokio::test]
async fn non_get_is_rejected_without_dispatching() {
    let state = Arc::new(AppState::local().expect("local state"));
    let response = handler(request(Method::POST, "/cases/case-regular"), state)
        .await
        .expect("response");
    assert_eq!(response.status(), 405);
    assert_eq!(response.headers()["allow"], "GET");
}

#[tokio::test]
async fn noisy_case_abstains_and_requests_reacquisition() {
    let state = Arc::new(AppState::local().expect("local state"));
    let response = handler(request(Method::GET, "/cases/case-noisy"), state)
        .await
        .expect("response");
    let body = body_text(response).await;
    let value: serde_json::Value = serde_json::from_str(&body).expect("JSON");
    assert_eq!(value["abstain_reason"], "noise");
    assert_eq!(value["prediction"], serde_json::Value::Null);
    assert_eq!(value["recommendation"]["action"], "REACQUIRE_FOR_REVIEW");
}

#[tokio::test]
async fn configured_cors_only_echoes_matching_origin() {
    let config = SecurityConfig::with_allowed_origin(Some("https://demo.invalid".into()));
    let state = Arc::new(AppState::with_security(config).expect("local state"));
    let mut request = request(Method::GET, "/health");
    request.headers_mut().insert(
        "origin",
        lambda_http::http::HeaderValue::from_static("https://demo.invalid"),
    );
    let response = handler(request, state).await.expect("response");
    assert_eq!(
        response.headers()["access-control-allow-origin"],
        "https://demo.invalid"
    );
}
