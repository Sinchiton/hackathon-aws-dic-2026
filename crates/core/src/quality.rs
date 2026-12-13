use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Good,
    Limited,
    Poor,
}

#[cfg(test)]
mod tests {
    use super::Quality;

    #[test]
    fn quality_round_trips() {
        for quality in [Quality::Good, Quality::Limited, Quality::Poor] {
            let json = serde_json::to_string(&quality).expect("quality serializes");
            let decoded: Quality = serde_json::from_str(&json).expect("quality parses");
            assert_eq!(decoded, quality);
        }
    }
}
