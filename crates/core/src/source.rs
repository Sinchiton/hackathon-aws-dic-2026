use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Dataset,
    Method,
    Guideline,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<SourceKind>,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doi: Option<String>,
    pub year: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<String>,
    pub section: String,
    pub review_status: String,
    pub license_reuse_status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reuse: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::Source;

    #[test]
    fn source_round_trips() {
        let value = Source {
            id: "src-1".into(),
            title: "Synthetic source metadata".into(),
            kind: None,
            url: "https://example.invalid/source".into(),
            doi: None,
            year: 2026,
            venue: None,
            section: "methods".into(),
            review_status: "reviewed".into(),
            license_reuse_status: "synthetic".into(),
            reuse: None,
        };
        let json = serde_json::to_string(&value).expect("source serializes");
        let decoded: Source = serde_json::from_str(&json).expect("source parses");
        assert_eq!(decoded, value);
    }
}
