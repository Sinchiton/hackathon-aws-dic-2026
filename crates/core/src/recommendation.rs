use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[allow(non_camel_case_types)]
pub enum RecommendationAction {
    REVIEW,
    ROUTINE_REVIEW,
    REACQUIRE_FOR_REVIEW,
    INDETERMINATE,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recommendation {
    pub action: RecommendationAction,
    pub evidence_ids: Vec<String>,
    pub caveats: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::{Recommendation, RecommendationAction};

    #[test]
    fn recommendation_round_trips_for_each_action() {
        for action in [
            RecommendationAction::REVIEW,
            RecommendationAction::ROUTINE_REVIEW,
            RecommendationAction::REACQUIRE_FOR_REVIEW,
            RecommendationAction::INDETERMINATE,
        ] {
            let value = Recommendation {
                action,
                evidence_ids: vec!["ev-1".into()],
                caveats: vec!["human review required".into()],
            };
            let json = serde_json::to_string(&value).expect("recommendation serializes");
            let decoded: Recommendation =
                serde_json::from_str(&json).expect("recommendation parses");
            assert_eq!(decoded, value);
        }
    }
}
