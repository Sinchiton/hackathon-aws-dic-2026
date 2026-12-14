use serde::{Deserialize, Serialize};

/// Reason why a model or adapter must not produce a substantive conclusion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbstainReason {
    Noise,
    InsufficientBeats,
    MissingVariables,
    OutOfDomain,
    Error,
}

/// Structured result used when processing abstains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Abstention {
    pub abstain_reason: AbstainReason,
}

impl Abstention {
    pub const fn new(abstain_reason: AbstainReason) -> Self {
        Self { abstain_reason }
    }
}

/// Return a typed abstention reason for the caller to propagate.
pub const fn abstain(reason: AbstainReason) -> Abstention {
    Abstention::new(reason)
}

#[cfg(test)]
mod tests {
    use super::{abstain, AbstainReason, Abstention};

    #[test]
    fn every_abstention_reason_round_trips() {
        let reasons = [
            AbstainReason::Noise,
            AbstainReason::InsufficientBeats,
            AbstainReason::MissingVariables,
            AbstainReason::OutOfDomain,
            AbstainReason::Error,
        ];

        for reason in reasons {
            let value = abstain(reason);
            let json = serde_json::to_string(&value).expect("abstention serializes");
            let decoded: Abstention = serde_json::from_str(&json).expect("abstention parses");
            assert_eq!(decoded, value);
            if reason == AbstainReason::InsufficientBeats {
                assert_eq!(json, r#"{"abstain_reason":"insufficient_beats"}"#);
            }
        }
    }

    #[test]
    fn abstain_returns_the_requested_reason() {
        assert_eq!(
            abstain(AbstainReason::Noise).abstain_reason,
            AbstainReason::Noise
        );
        assert_eq!(
            abstain(AbstainReason::InsufficientBeats).abstain_reason,
            AbstainReason::InsufficientBeats
        );
        assert_eq!(
            abstain(AbstainReason::MissingVariables).abstain_reason,
            AbstainReason::MissingVariables
        );
        assert_eq!(
            abstain(AbstainReason::OutOfDomain).abstain_reason,
            AbstainReason::OutOfDomain
        );
        assert_eq!(
            abstain(AbstainReason::Error).abstain_reason,
            AbstainReason::Error
        );
    }
}
