use super::tests::{json_request, model_json, text, KEY};
use super::ChatSettings;
use crate::{handler::handler, state::AppState};
use lambda_http::{Body, Request};
use std::{path::Path, sync::Arc};
use vitalgraph_aws_adapter::{FakeChatModel, FileSystemObjectStore, ObjectStoreCaseRepository};
use vitalgraph_model::ModelArtifact;

#[tokio::test]
async fn public_cases_issue_tokens_that_round_trip_through_chat() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut state = AppState::local().expect("local state");
    state.repository = Arc::new(
        ObjectStoreCaseRepository::new(FileSystemObjectStore::new(root.join("data/cases")), "")
            .expect("case repository"),
    );
    let artifact = std::fs::read_to_string(root.join("artifacts/model.json")).expect("artifact");
    state.artifact = ModelArtifact::from_json(&artifact).expect("verified artifact");
    state.chat = ChatSettings::for_test(KEY, Arc::new(FakeChatModel::response(model_json())));
    let state = Arc::new(state);
    for path in ["/api/cases/case-af-clean-1", "/api/cases/case-af-clean-2"] {
        let mut request = Request::new(Body::Empty);
        *request.uri_mut() = path.parse().expect("case URI");
        let response = handler(request, Arc::clone(&state)).await.expect("case");
        assert_eq!(response.status(), 200);
        let value: serde_json::Value = serde_json::from_str(&text(response).await).expect("JSON");
        let token = value["analysis_token"]
            .as_str()
            .unwrap_or_else(|| panic!("missing analysis_token for {path}"));
        println!("{path}: signed token {} bytes", token.len());
        let response = handler(
            json_request(serde_json::json!({
                "analysis_token": token,
                "question": "¿Qué limita esta medición?",
                "focus_evidence_id": "ev-quality",
            })),
            Arc::clone(&state),
        )
        .await
        .expect("chat");
        assert_eq!(response.status(), 200, "{path}");
    }
}
