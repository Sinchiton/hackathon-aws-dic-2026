use serde::{Deserialize, Serialize};

use crate::{AbstainReason, Contribution, Quality};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScoreKind {
    RawScore,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Prediction {
    pub model_id: String,
    pub model_version: String,
    pub target: String,
    pub score: f64,
    pub score_kind: ScoreKind,
    pub quality: Quality,
    pub abstain_reason: Option<AbstainReason>,
    pub features: Vec<String>,
    pub contributions: Vec<Contribution>,
}

impl Prediction {
    pub fn with_abstain_reason(mut self, reason: AbstainReason) -> Self {
        self.abstain_reason = Some(reason);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{Prediction, ScoreKind};
    use crate::{AbstainReason, Contribution, Quality};

    fn prediction() -> Prediction {
        Prediction {
            model_id: "baseline-rhythm".into(),
            model_version: "v1".into(),
            target: "rhythm_present".into(),
            score: 0.42,
            score_kind: ScoreKind::RawScore,
            quality: Quality::Limited,
            abstain_reason: None,
            features: vec!["mean_rr".into()],
            contributions: vec![Contribution {
                feature: "mean_rr".into(),
                weight: 0.2,
                standardized_value: 1.1,
                logit: 0.22,
            }],
        }
    }

    #[test]
    fn prediction_round_trips() {
        let value = prediction();
        let json = serde_json::to_string(&value).expect("prediction serializes");
        let decoded: Prediction = serde_json::from_str(&json).expect("prediction parses");
        assert_eq!(decoded, value);
    }

    #[test]
    fn prediction_can_carry_an_abstention_reason() {
        let value = prediction().with_abstain_reason(AbstainReason::Noise);
        assert_eq!(value.abstain_reason, Some(AbstainReason::Noise));
    }
}
