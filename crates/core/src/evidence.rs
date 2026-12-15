use serde::{Deserialize, Serialize};

use crate::{Contribution, Locator};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Support,
    Against,
    Uncertain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceScope {
    Local,
    Global,
    Temporal,
    Quality,
    Predictive,
    Scientific,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidenceItem {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<EvidenceScope>,
    pub observation_id: Option<String>,
    pub locator: Option<Locator>,
    pub claim: String,
    pub direction: Direction,
    pub contribution: Option<Contribution>,
    pub method: String,
    pub source_ids: Vec<String>,
    pub limitations: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::{Direction, EvidenceItem};
    use crate::{Contribution, Locator};

    #[test]
    fn evidence_round_trips_for_each_direction() {
        for direction in [Direction::Support, Direction::Against, Direction::Uncertain] {
            let value = EvidenceItem {
                id: "ev-1".into(),
                scope: Some(super::EvidenceScope::Local),
                observation_id: Some("obs-1".into()),
                locator: Some(Locator::Text { start: 0, end: 10 }),
                claim: "synthetic fixture claim".into(),
                direction,
                contribution: Some(Contribution {
                    feature: "mean_rr".into(),
                    weight: 0.2,
                    standardized_value: 1.0,
                    logit: 0.2,
                }),
                method: "logistic_baseline".into(),
                source_ids: vec!["src-1".into()],
                limitations: vec!["synthetic only".into()],
            };
            let json = serde_json::to_string(&value).expect("evidence serializes");
            let decoded: EvidenceItem = serde_json::from_str(&json).expect("evidence parses");
            assert_eq!(decoded, value);
        }
    }
}
