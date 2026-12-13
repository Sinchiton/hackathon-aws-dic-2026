use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub url: String,
    pub year: u16,
    pub section: String,
    pub review_status: String,
    pub license_reuse_status: String,
}

#[cfg(test)]
mod tests {
    use super::Source;

    #[test]
    fn source_round_trips() {
        let value = Source {
            id: "src-1".into(),
            title: "Synthetic source metadata".into(),
            url: "https://example.invalid/source".into(),
            year: 2026,
            section: "methods".into(),
            review_status: "reviewed".into(),
            license_reuse_status: "synthetic".into(),
        };
        let json = serde_json::to_string(&value).expect("source serializes");
        let decoded: Source = serde_json::from_str(&json).expect("source parses");
        assert_eq!(decoded, value);
    }
}
