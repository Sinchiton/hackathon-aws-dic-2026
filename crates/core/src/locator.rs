use serde::{Deserialize, Serialize};

/// Location of an observation in its source payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Locator {
    #[serde(rename = "signal")]
    Signal {
        channel: String,
        start_sample: usize,
        end_sample: usize,
        sampling_hz: f64,
    },
    #[serde(rename = "table")]
    Table { row: usize, field: String },
    #[serde(rename = "image")]
    Image {
        frame: usize,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    },
    #[serde(rename = "text")]
    Text { start: usize, end: usize },
    #[serde(rename = "time_window")]
    TimeWindow { start: f64, end: f64 },
}

#[cfg(test)]
mod tests {
    use super::Locator;

    #[test]
    fn every_locator_variant_round_trips_with_the_expected_tag() {
        let locators = [
            Locator::Signal {
                channel: "lead_i".into(),
                start_sample: 12,
                end_sample: 42,
                sampling_hz: 250.0,
            },
            Locator::Table {
                row: 3,
                field: "heart_rate".into(),
            },
            Locator::Image {
                frame: 7,
                x: 1.5,
                y: 2.5,
                w: 10.0,
                h: 11.0,
            },
            Locator::Text { start: 8, end: 13 },
            Locator::TimeWindow {
                start: 0.25,
                end: 1.75,
            },
        ];
        let tags = ["signal", "table", "image", "text", "time_window"];

        for (locator, tag) in locators.iter().zip(tags) {
            let json = serde_json::to_value(locator).expect("locator serializes");
            assert_eq!(json["kind"], tag);
            let decoded: Locator = serde_json::from_value(json).expect("locator parses");
            assert_eq!(&decoded, locator);
        }
    }
}
