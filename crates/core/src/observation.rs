use serde::{Deserialize, Serialize};

use crate::{Locator, Quality};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ObservationValue {
    Number(f64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    pub id: String,
    pub code: String,
    pub value: ObservationValue,
    pub unit: String,
    pub reference_range: Option<String>,
    pub quality: Quality,
    pub locator: Locator,
}

#[cfg(test)]
mod tests {
    use super::{Observation, ObservationValue};
    use crate::{Locator, Quality};

    fn observation(value: ObservationValue) -> Observation {
        Observation {
            id: "obs-1".into(),
            code: "rr_interval".into(),
            value,
            unit: "ms".into(),
            reference_range: Some("400-1200".into()),
            quality: Quality::Good,
            locator: Locator::Signal {
                channel: "lead_i".into(),
                start_sample: 100,
                end_sample: 200,
                sampling_hz: 250.0,
            },
        }
    }

    #[test]
    fn numeric_observation_round_trips() {
        let value = observation(ObservationValue::Number(820.0));
        let json = serde_json::to_string(&value).expect("observation serializes");
        let decoded: Observation = serde_json::from_str(&json).expect("observation parses");
        assert_eq!(decoded, value);
    }

    #[test]
    fn text_observation_round_trips() {
        let value = observation(ObservationValue::Text("regular".into()));
        let json = serde_json::to_string(&value).expect("observation serializes");
        let decoded: Observation = serde_json::from_str(&json).expect("observation parses");
        assert_eq!(decoded, value);
    }
}
