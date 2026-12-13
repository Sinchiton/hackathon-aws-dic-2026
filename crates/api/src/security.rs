use lambda_http::http::HeaderValue;

pub const MAX_CASE_ID_LENGTH: usize = 64;

#[derive(Clone, Debug, Default)]
pub struct SecurityConfig {
    allowed_origin: Option<String>,
}

impl SecurityConfig {
    pub fn from_env() -> Self {
        let allowed_origin = std::env::var("VITALGRAPH_CORS_ORIGIN")
            .ok()
            .map(|origin| origin.trim().to_owned())
            .filter(|origin| !origin.is_empty());
        Self { allowed_origin }
    }

    pub fn with_allowed_origin(origin: Option<String>) -> Self {
        Self {
            allowed_origin: origin.filter(|value| !value.trim().is_empty()),
        }
    }

    pub fn apply_headers(
        &self,
        response: &mut lambda_http::Response<lambda_http::Body>,
        request_origin: Option<&HeaderValue>,
    ) {
        let headers = response.headers_mut();
        headers.insert("content-type", HeaderValue::from_static("application/json"));
        headers.insert("cache-control", HeaderValue::from_static("no-store"));
        headers.insert(
            "x-content-type-options",
            HeaderValue::from_static("nosniff"),
        );
        headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
        headers.insert(
            "content-security-policy",
            HeaderValue::from_static("frame-ancestors 'none'"),
        );
        headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
        headers.insert(
            "permissions-policy",
            HeaderValue::from_static("camera=(), geolocation=(), microphone=()"),
        );
        headers.insert(
            "strict-transport-security",
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
        if let (Some(allowed), Some(origin)) = (&self.allowed_origin, request_origin) {
            if origin.to_str().ok() == Some(allowed.as_str()) {
                if let Ok(value) = HeaderValue::from_str(allowed) {
                    headers.insert("access-control-allow-origin", value);
                    headers.insert("vary", HeaderValue::from_static("Origin"));
                }
            }
        }
    }
}

pub fn valid_case_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_CASE_ID_LENGTH
        && !id.starts_with('-')
        && !id.ends_with('-')
        && !id.contains("--")
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::valid_case_id;

    #[test]
    fn case_id_validation_is_strict() {
        assert!(valid_case_id("case-regular"));
        assert!(!valid_case_id("../case-regular"));
        assert!(!valid_case_id("Case-Regular"));
        assert!(!valid_case_id("case--regular"));
        assert!(!valid_case_id("case/regular"));
        assert!(!valid_case_id("a".repeat(65).as_str()));
    }
}
