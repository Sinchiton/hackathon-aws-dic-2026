use lambda_http::Body;
use serde::Deserialize;

pub(crate) const MAX_REQUEST_BYTES: usize = 96 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UploadRequest {
    pub(crate) hea: String,
    pub(crate) mat_b64: String,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ParseError {
    TooLarge,
    Invalid,
}

pub(crate) fn parse(body: &Body) -> Result<UploadRequest, ParseError> {
    let bytes = match body {
        Body::Empty => return Err(ParseError::Invalid),
        Body::Text(text) => text.as_bytes(),
        Body::Binary(bytes) => bytes.as_slice(),
        _ => return Err(ParseError::Invalid),
    };
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(ParseError::TooLarge);
    }
    serde_json::from_slice(bytes).map_err(|_| ParseError::Invalid)
}
