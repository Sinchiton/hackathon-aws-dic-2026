use std::collections::HashSet;

use thiserror::Error;

use crate::{EvidenceItem, Recommendation, Source};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReferenceValidationError {
    #[error("recommendation references missing evidence_id `{0}`")]
    MissingEvidenceId(String),
    #[error("evidence `{evidence_id}` references missing source_id `{source_id}`")]
    MissingSourceId {
        evidence_id: String,
        source_id: String,
    },
}

/// Validate every source_id in evidence and every evidence_id in a recommendation.
pub fn validate_references(
    evidence: &[EvidenceItem],
    sources: &[Source],
    recommendation: &Recommendation,
) -> Result<(), ReferenceValidationError> {
    let source_ids: HashSet<&str> = sources.iter().map(|source| source.id.as_str()).collect();
    for item in evidence {
        for source_id in &item.source_ids {
            if !source_ids.contains(source_id.as_str()) {
                return Err(ReferenceValidationError::MissingSourceId {
                    evidence_id: item.id.clone(),
                    source_id: source_id.clone(),
                });
            }
        }
    }

    let evidence_ids: HashSet<&str> = evidence.iter().map(|item| item.id.as_str()).collect();
    for evidence_id in &recommendation.evidence_ids {
        if !evidence_ids.contains(evidence_id.as_str()) {
            return Err(ReferenceValidationError::MissingEvidenceId(
                evidence_id.clone(),
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{validate_references, ReferenceValidationError};
    use crate::{Direction, EvidenceItem, Recommendation, RecommendationAction, Source};

    fn source() -> Source {
        Source {
            id: "src-1".into(),
            title: "Synthetic source".into(),
            kind: None,
            url: "https://example.invalid/source".into(),
            doi: None,
            year: 2026,
            venue: None,
            section: "methods".into(),
            review_status: "reviewed".into(),
            license_reuse_status: "synthetic".into(),
            reuse: None,
        }
    }

    fn evidence(source_ids: Vec<&str>) -> EvidenceItem {
        EvidenceItem {
            id: "ev-1".into(),
            scope: None,
            observation_id: None,
            locator: None,
            claim: "synthetic claim".into(),
            direction: Direction::Uncertain,
            contribution: None,
            method: "fixture".into(),
            source_ids: source_ids.into_iter().map(str::to_owned).collect(),
            limitations: vec!["synthetic".into()],
        }
    }

    fn recommendation(evidence_ids: Vec<&str>) -> Recommendation {
        Recommendation {
            action: RecommendationAction::REVIEW,
            evidence_ids: evidence_ids.into_iter().map(str::to_owned).collect(),
            caveats: vec![],
        }
    }

    #[test]
    fn valid_source_and_evidence_references_pass() {
        let evidence = vec![evidence(vec!["src-1"])];
        let result = validate_references(&evidence, &[source()], &recommendation(vec!["ev-1"]));
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn missing_source_id_is_rejected() {
        let result = validate_references(
            &[evidence(vec!["src-missing"])],
            &[source()],
            &recommendation(vec!["ev-1"]),
        );
        assert_eq!(
            result,
            Err(ReferenceValidationError::MissingSourceId {
                evidence_id: "ev-1".into(),
                source_id: "src-missing".into(),
            })
        );
    }

    #[test]
    fn missing_evidence_id_is_rejected() {
        let result = validate_references(
            &[evidence(vec!["src-1"])],
            &[source()],
            &recommendation(vec!["ev-missing"]),
        );
        assert_eq!(
            result,
            Err(ReferenceValidationError::MissingEvidenceId(
                "ev-missing".into()
            ))
        );
    }
}
