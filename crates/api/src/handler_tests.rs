use super::*;
use lambda_http::http::Method;
use vitalgraph_aws_adapter::{
    ArtifactLoader, CaseRepository, FileSystemObjectStore, InMemoryObjectStore,
    ObjectStoreCaseRepository,
};
use vitalgraph_core::RecommendationAction;
use vitalgraph_evidence::EvidenceEngine;

fn embedded_real_case() -> Vec<u8> {
    let mut value: serde_json::Value =
        serde_json::from_str(include_str!("../../../data/cases/case-irregular.json"))
            .expect("real case JSON");
    let signal = value["signal_mv"]
        .as_array()
        .expect("real signal")
        .iter()
        .take(1_800)
        .cloned()
        .collect::<Vec<_>>();
    value["signal_mv"] = serde_json::Value::Array(signal);
    serde_json::to_vec(&value).expect("embedded case JSON")
}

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
    assert_eq!(value["narrative_source"], "template");
    assert_eq!(value["disclaimer"], crate::DISCLAIMER);
    let signal = value["signal"].as_array().expect("signal array");
    assert!(!signal.is_empty());
    assert_eq!(
        value["exam"]["modality"]["sampling_hz"].as_f64(),
        Some(100.0)
    );
    assert_eq!(value["attribution"], serde_json::Value::Null);
    assert_eq!(value["source_record"], serde_json::Value::Null);
    assert_eq!(value["reference_class"], serde_json::Value::Null);
}

#[tokio::test]
async fn handler_returns_metadata_for_embedded_real_case() {
    let store = InMemoryObjectStore::new([("case-irregular.json".into(), embedded_real_case())]);
    let repository = ObjectStoreCaseRepository::new(store, "").expect("case repository");
    let mut state = AppState::local().expect("local state");
    state.repository = Arc::new(repository);
    let response = handler(
        request(Method::GET, "/cases/case-irregular"),
        Arc::new(state),
    )
    .await
    .expect("response");
    assert_eq!(response.status(), 200);
    let value: serde_json::Value = serde_json::from_str(&body_text(response).await).expect("JSON");
    assert_eq!(value["source_record"], "A03081");
    assert_eq!(value["reference_class"], "A");
    assert!(value["attribution"].as_str().is_some());
    assert_eq!(value["signal"].as_array().expect("signal").len(), 1_800);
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

#[test]
#[ignore = "lee data/cases y artifacts/model.json reales"]
fn real_cases_use_verified_model_and_quality_gates() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = FileSystemObjectStore::new(root.join("data/cases"));
    let repository = ObjectStoreCaseRepository::new(cases, "").expect("case repository");
    let artifacts = FileSystemObjectStore::new(root.join("artifacts"));
    let model = ArtifactLoader::new(Arc::new(artifacts), "model.json")
        .load_verified()
        .expect("verified model");
    let engine = EvidenceEngine::default();

    let noisy = repository
        .get_case("case-noisy")
        .expect("noisy lookup")
        .expect("noisy case");
    let noisy_report = engine
        .analyze(&noisy.signal, noisy.fs_hz, model.artifact(), noisy.id)
        .expect("noisy analysis");
    assert_eq!(
        noisy_report.recommendation.action,
        RecommendationAction::REACQUIRE_FOR_REVIEW
    );

    let irregular = repository
        .get_case("case-irregular")
        .expect("irregular lookup")
        .expect("irregular case");
    let irregular_report = engine
        .analyze(
            &irregular.signal,
            irregular.fs_hz,
            model.artifact(),
            irregular.id,
        )
        .expect("irregular analysis");
    assert_eq!(
        irregular_report.recommendation.action,
        RecommendationAction::REACQUIRE_FOR_REVIEW
    );
}

#[tokio::test]
async fn api_prefix_is_accepted_for_same_origin_routing() {
    let state = Arc::new(AppState::local().expect("local state"));
    let health = handler(request(Method::GET, "/api/health"), Arc::clone(&state))
        .await
        .expect("response");
    assert_eq!(health.status(), 200);
    let case = handler(
        request(Method::GET, "/api/cases/case-regular"),
        Arc::clone(&state),
    )
    .await
    .expect("response");
    assert_eq!(case.status(), 200);
    for path in [
        "/api",
        "/api/",
        "/apix/health",
        "/api/api/health",
        "/api/cases/../health",
    ] {
        let response = handler(request(Method::GET, path), Arc::clone(&state))
            .await
            .expect("response");
        assert_eq!(response.status(), 404, "{path}");
    }
}
