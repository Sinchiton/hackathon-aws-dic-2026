use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Contribution {
    pub feature: String,
    pub weight: f64,
    pub standardized_value: f64,
    pub logit: f64,
}

#[cfg(test)]
mod tests {
    use super::Contribution;

    #[test]
    fn contribution_round_trips() {
        let value = Contribution {
            feature: "mean_rr".into(),
            weight: 0.2,
            standardized_value: 1.1,
            logit: 0.22,
        };
        let json = serde_json::to_string(&value).expect("contribution serializes");
        let decoded: Contribution = serde_json::from_str(&json).expect("contribution parses");
        assert_eq!(decoded, value);
    }
}
