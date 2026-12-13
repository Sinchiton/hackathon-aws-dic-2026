use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Exam {
    pub id: String,
    pub kind: String,
    pub provenance: String,
    pub schema_version: String,
    pub payload_ref: String,
    pub modality: ModalityMetadata,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModalityMetadata {
    pub name: String,
    pub leads: Vec<String>,
    pub sampling_hz: f64,
}

#[cfg(test)]
mod tests {
    use super::{Exam, ModalityMetadata};

    #[test]
    fn exam_round_trips() {
        let exam = Exam {
            id: "case-001".into(),
            kind: "rhythm_review".into(),
            provenance: "synthetic".into(),
            schema_version: "v1".into(),
            payload_ref: "fixture://case-001".into(),
            modality: ModalityMetadata {
                name: "ECG".into(),
                leads: vec!["I".into(), "II".into()],
                sampling_hz: 250.0,
            },
        };
        let json = serde_json::to_string(&exam).expect("exam serializes");
        let decoded: Exam = serde_json::from_str(&json).expect("exam parses");
        assert_eq!(decoded, exam);
    }
}
