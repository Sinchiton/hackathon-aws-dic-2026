use vitalgraph_core::Source;

/// Fuente de datos descrita en docs/RESOURCES.md; no contiene texto de guías.
pub const SOURCE_ID: &str = "src-physionet-challenge-2017";

/// Catálogo mínimo de enlaces y metadatos registrados en RESOURCES.md.
pub fn source_catalog() -> Vec<Source> {
    vec![
        Source {
            id: SOURCE_ID.into(),
            title: "PhysioNet Challenge 2017".into(),
            url: "https://physionet.org/content/challenge-2017/1.0.0/".into(),
            year: 2017,
            section: "datasets públicos candidatos".into(),
            review_status: "PENDIENTE".into(),
            license_reuse_status: "ODC-BY 1.0; verificar términos específicos".into(),
        },
        Source {
            id: "src-acc-aha-af-2023".into(),
            title: "ACC/AHA/ACCP/HRS AF 2023".into(),
            url: "https://doi.org/10.1016/j.jacc.2023.08.017".into(),
            year: 2023,
            section: "4.2.2".into(),
            review_status: "PENDIENTE".into(),
            license_reuse_status: "PENDIENTE".into(),
        },
        Source {
            id: "src-esc-af-2024".into(),
            title: "ESC AF 2024".into(),
            url: "https://doi.org/10.1093/eurheartj/ehae176".into(),
            year: 2024,
            section: "PENDIENTE".into(),
            review_status: "PENDIENTE".into(),
            license_reuse_status: "PENDIENTE".into(),
        },
    ]
}
