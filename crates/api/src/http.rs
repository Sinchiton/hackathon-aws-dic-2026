use lambda_http::{Body, Response};

pub(crate) fn json_response<T: serde::Serialize>(status: u16, value: &T) -> Response<Body> {
    let body =
        serde_json::to_string(value).unwrap_or_else(|_| "{\"error\":\"internal_error\"}".into());
    Response::builder()
        .status(status)
        .body(Body::Text(body))
        .expect("respuesta HTTP válida")
}

pub(crate) fn generic_response(status: u16, code: &'static str) -> Response<Body> {
    json_response(status, &serde_json::json!({ "error": code }))
}

pub(crate) fn not_found() -> Response<Body> {
    generic_response(404, "not_found")
}

pub(crate) fn method_not_allowed(allow: &'static str) -> Response<Body> {
    let mut response = generic_response(405, "method_not_allowed");
    response
        .headers_mut()
        .insert("allow", lambda_http::http::HeaderValue::from_static(allow));
    response
}
