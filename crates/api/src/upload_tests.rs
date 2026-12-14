use std::sync::Arc;

use base64::{engine::general_purpose::STANDARD, Engine};
use lambda_http::http::Method;
use lambda_http::{Body, Request, Response};
use vitalgraph_aws_adapter::CaseRecord;

use super::super::{handler, state::AppState};
use super::{upload_request::MAX_REQUEST_BYTES, UploadSettings};

fn request(method: Method, body: String) -> Request {
    let mut request = Request::new(Body::Text(body));
    *request.method_mut() = method;
    *request.uri_mut() = "/api/analyze".parse().expect("URI válida");
    request
        .headers_mut()
        .insert("content-type", "application/json".parse().expect("header"));
    request
}

fn json_body(hea: &str, mat: &[u8]) -> String {
    serde_json::json!({
        "hea": hea,
        "mat_b64": STANDARD.encode(mat),
    })
    .to_string()
}

fn state(mode: &str) -> Arc<AppState> {
    let mut state = AppState::local().expect("estado local");
    state.upload = UploadSettings::for_test(mode);
    Arc::new(state)
}

async fn body_text(response: Response<Body>) -> String {
    match response.into_body() {
        Body::Text(text) => text,
        Body::Binary(bytes) => String::from_utf8(bytes).expect("JSON UTF-8"),
        Body::Empty => String::new(),
        _ => String::new(),
    }
}

fn mat_bytes(count: usize) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(24 + count * 2);
    bytes.extend_from_slice(&30_i32.to_le_bytes());
    bytes.extend_from_slice(&1_i32.to_le_bytes());
    bytes.extend_from_slice(&(count as i32).to_le_bytes());
    bytes.extend_from_slice(&0_i32.to_le_bytes());
    bytes.extend_from_slice(&4_i32.to_le_bytes());
    bytes.extend_from_slice(b"val\0");
    bytes.resize(24 + count * 2, 0);
    bytes
}

const SHORT_HEA: &str = "upload 1 300 2699\nupload.mat 16 1000/mV\n";
const VALID_HEA: &str = "upload 1 300 2700\nupload.mat 16 1000/mV\n";

#[tokio::test]
async fn rejects_malformed_inputs_with_generic_errors() {
    let test_cases = [
        (
            "cabecera falsa",
            json_body("falsa", &mat_bytes(2_700)),
            "invalid_record",
        ),
        (
            "mat truncado",
            json_body(VALID_HEA, &mat_bytes(2_700)[..5_423]),
            "invalid_record",
        ),
        (
            "tipo distinto",
            json_body(VALID_HEA, &wrong_type_mat()),
            "invalid_record",
        ),
        (
            "longitud declarada gigante",
            json_body(
                "upload 1 300 999999999\nupload.mat 16 1000/mV\n",
                &mat_bytes(2_700),
            ),
            "invalid_record",
        ),
        (
            "base64 inválido",
            serde_json::json!({"hea": VALID_HEA, "mat_b64": "%%%"}).to_string(),
            "invalid_record",
        ),
        (
            "frecuencia distinta",
            json_body(&VALID_HEA.replacen("300", "301", 1), &mat_bytes(2_700)),
            "invalid_record",
        ),
        (
            "duración corta",
            json_body(SHORT_HEA, &mat_bytes(2_699)),
            "invalid_record",
        ),
    ];
    for (name, body, error) in test_cases {
        let response = handler(request(Method::POST, body), state("open"))
            .await
            .expect("response");
        assert_eq!(response.status(), 422, "{name}");
        assert_eq!(
            body_text(response).await,
            format!(r#"{{"error":"{error}"}}"#)
        );
    }
}

fn wrong_type_mat() -> Vec<u8> {
    let mut bytes = mat_bytes(2_700);
    bytes[0..4].copy_from_slice(&20_i32.to_le_bytes());
    bytes
}

#[tokio::test]
async fn enforces_transport_and_json_contract() {
    let oversized = serde_json::json!({
        "hea": VALID_HEA,
        "mat_b64": "A".repeat(MAX_REQUEST_BYTES),
    })
    .to_string();
    let mut too_large = request(Method::POST, oversized);
    let response = handler(too_large, state("open")).await.expect("response");
    assert_eq!(response.status(), 413);

    too_large = request(Method::POST, "{}".into());
    too_large
        .headers_mut()
        .insert("content-type", "text/plain".parse().expect("header"));
    let response = handler(too_large, state("open")).await.expect("response");
    assert_eq!(response.status(), 415);

    let unknown = serde_json::json!({
        "hea": VALID_HEA,
        "mat_b64": STANDARD.encode(mat_bytes(2_700)),
        "extra": 1,
    })
    .to_string();
    let response = handler(request(Method::POST, unknown), state("open"))
        .await
        .expect("response");
    assert_eq!(response.status(), 400);
    assert_eq!(body_text(response).await, r#"{"error":"invalid_request"}"#);

    let response = handler(request(Method::GET, String::new()), state("open"))
        .await
        .expect("response");
    assert_eq!(response.status(), 405);
}

#[tokio::test]
async fn catalog_and_mode_gates_are_generic() {
    let response = handler(request(Method::POST, String::new()), state("off"))
        .await
        .expect("response");
    assert_eq!(response.status(), 404);

    let hea = include_str!("../../../web/public/samples/A07042.hea");
    let mat = include_bytes!("../../../web/public/samples/A07042.mat");
    let response = handler(
        request(Method::POST, json_body(&format!("{hea}\n"), mat)),
        state("catalog"),
    )
    .await
    .expect("response");
    assert_eq!(response.status(), 422);
    assert_eq!(body_text(response).await, r#"{"error":"not_in_catalog"}"#);
}

#[tokio::test]
async fn samples_are_catalogued_and_match_case_analysis() {
    let samples = [
        (
            "A07042",
            include_str!("../../../web/public/samples/A07042.hea"),
            include_bytes!("../../../web/public/samples/A07042.mat").as_slice(),
            include_str!("../../../data/cases/case-af-clean-1.json"),
        ),
        (
            "A07028",
            include_str!("../../../web/public/samples/A07028.hea"),
            include_bytes!("../../../web/public/samples/A07028.mat").as_slice(),
            include_str!("../../../data/cases/case-af-clean-2.json"),
        ),
        (
            "A02231",
            include_str!("../../../web/public/samples/A02231.hea"),
            include_bytes!("../../../web/public/samples/A02231.mat").as_slice(),
            include_str!("../../../data/cases/case-normal-1.json"),
        ),
        (
            "A02446",
            include_str!("../../../web/public/samples/A02446.hea"),
            include_bytes!("../../../web/public/samples/A02446.mat").as_slice(),
            include_str!("../../../data/cases/case-other-1.json"),
        ),
        (
            "A03081",
            include_str!("../../../web/public/samples/A03081.hea"),
            include_bytes!("../../../web/public/samples/A03081.mat").as_slice(),
            include_str!("../../../data/cases/case-irregular.json"),
        ),
    ];
    for (record_id, hea, mat, fixture_json) in samples {
        let state = state("catalog");
        let response = handler(
            request(Method::POST, json_body(hea, mat)),
            Arc::clone(&state),
        )
        .await
        .expect("response");
        assert_eq!(response.status(), 200, "{record_id}");
        let actual: serde_json::Value =
            serde_json::from_str(&body_text(response).await).expect("JSON");
        assert!(actual["case_id"]
            .as_str()
            .is_some_and(|id| id.starts_with("upload-")));
        assert!(actual["source_record"].is_null(), "{record_id} source leak");
        assert!(
            actual["reference_class"].is_null(),
            "{record_id} class leak"
        );
        let fixture: CaseRecord = serde_json::from_str(fixture_json).expect("fixture");
        let expected = super::super::cases::analyze_record(&state, &fixture).expect("analysis");
        let expected = serde_json::to_value(expected).expect("response JSON");
        assert_eq!(
            actual["prediction"], expected["prediction"],
            "{record_id} prediction"
        );
        assert_eq!(
            actual["abstain_reason"], expected["abstain_reason"],
            "{record_id} abstention"
        );
        assert_eq!(
            actual["observations"], expected["observations"],
            "{record_id} peaks"
        );
    }
}

#[tokio::test]
async fn a03081_abstains_for_insufficient_beats() {
    let hea = include_str!("../../../web/public/samples/A03081.hea");
    let mat = include_bytes!("../../../web/public/samples/A03081.mat");
    let response = handler(request(Method::POST, json_body(hea, mat)), state("catalog"))
        .await
        .expect("response");
    let value: serde_json::Value = serde_json::from_str(&body_text(response).await).expect("JSON");
    assert_eq!(value["abstain_reason"], "insufficient_beats");
    assert_eq!(value["prediction"], serde_json::Value::Null);
}

#[test]
fn upload_modes_have_the_declared_strings() {
    assert_eq!(UploadSettings::for_test("off").mode(), "off");
    assert_eq!(UploadSettings::for_test("catalog").mode(), "catalog");
    assert_eq!(UploadSettings::for_test("open").mode(), "open");
}
