use crate::{LabAdapter, LabError, LabRow, LabTable, SYNTHETIC_SOURCE_ID};
use vitalgraph_core::{
    validate_references, Direction, Recommendation, RecommendationAction, Source,
};

fn table() -> LabTable {
    LabTable {
        id: "fixture-lab-001".into(),
        rows: vec![
            LabRow {
                id: "obs-glucose".into(),
                code: "GLU-SYN".into(),
                value: 95.0,
                unit: " mg/dL ".into(),
                reference_range: Some("70-99".into()),
            },
            LabRow {
                id: "obs-sodium".into(),
                code: "NA-SYN".into(),
                value: 150.0,
                unit: "mmol/L".into(),
                reference_range: Some("135-145".into()),
            },
        ],
    }
}

#[test]
fn contract_serializes_locates_and_validates_references() {
    let table = table();
    let exam = LabAdapter::exam(&table).expect("synthetic exam validates");
    let rows = LabAdapter::normalize(&table).expect("rows normalize");
    let observations: Vec<_> = rows.iter().map(LabAdapter::observation).collect();
    let evidence: Vec<_> = rows.iter().map(LabAdapter::evidence).collect();
    let source = Source {
        id: SYNTHETIC_SOURCE_ID.into(),
        title: "Synthetic laboratory fixture".into(),
        kind: None,
        url: "https://example.invalid/vitalgraph/synthetic-lab".into(),
        doi: None,
        year: 2026,
        venue: None,
        section: "fixture".into(),
        review_status: "not-clinical".into(),
        license_reuse_status: "synthetic".into(),
        reuse: None,
    };
    let recommendation = Recommendation {
        action: RecommendationAction::REVIEW,
        evidence_ids: evidence.iter().map(|item| item.id.clone()).collect(),
        caveats: vec!["synthetic fixture; human review only".into()],
    };
    let json = serde_json::to_string(&(&exam, &observations, &evidence)).expect("serializes");
    assert!(json.contains("synthetic"));
    assert!(json.contains("\"kind\":\"table\""));
    assert_eq!(
        observations[0].locator,
        crate::locate(&table, 0, "value").unwrap()
    );
    assert_eq!(evidence[0].observation_id.as_deref(), Some("obs-glucose"));
    assert_eq!(evidence[0].direction, Direction::Support);
    assert_eq!(evidence[1].direction, Direction::Against);
    validate_references(&evidence, &[source], &recommendation).expect("references validate");
}

#[test]
fn rejects_missing_noisy_unknown_and_out_of_bounds_inputs() {
    let mut invalid = table();
    invalid.rows[0].unit = "mg/L".into();
    assert!(matches!(
        LabAdapter::validate(&invalid),
        Err(LabError::UnknownUnit { .. })
    ));
    invalid = table();
    invalid.rows[0].code = "  ".into();
    assert!(matches!(
        LabAdapter::validate(&invalid),
        Err(LabError::MissingField { .. })
    ));
    invalid = table();
    invalid.rows[0].reference_range = Some("99-70".into());
    assert!(matches!(
        LabAdapter::validate(&invalid),
        Err(LabError::ReversedReferenceRange { .. })
    ));
    invalid = table();
    invalid.rows[0].value = f64::NAN;
    assert!(matches!(
        LabAdapter::validate(&invalid),
        Err(LabError::NonFiniteValue { .. })
    ));
}

#[test]
fn features_preserve_normalized_order_and_units() {
    let rows = LabAdapter::normalize(&table()).unwrap();
    let features = LabAdapter::features(&rows);
    assert_eq!(features[0].unit, "mg/dL");
    assert_eq!(features[1].code, "NA-SYN");
}
