use vitalgraph_core::{Source, SourceKind};

/// Fuente de datos descrita en docs/RESOURCES.md; no contiene texto de guías.
pub const SOURCE_ID: &str = "src-physionet-challenge-2017";

/// Estado de revisión: la identidad (DOI, título, año) se comprobó contra Crossref/doi.org el 2026-12-13.
/// No significa que el contenido o la sección citada se haya revisado ni que valide este modelo.
pub const REVIEW_DOI_VERIFIED: &str = "identity_verified";

/// Catálogo de enlaces y metadatos (solo cita y enlace; no se reproduce contenido de guías).
pub fn source_catalog() -> Vec<Source> {
    vec![
        Source {
            id: SOURCE_ID.into(),
            title: "PhysioNet/Computing in Cardiology Challenge 2017".into(),
            kind: Some(SourceKind::Dataset),
            url: "https://doi.org/10.13026/d3hm-sf11".into(),
            doi: Some("10.13026/d3hm-sf11".into()),
            year: 2017,
            venue: Some("PhysioNet".into()),
            section: "Descripción de los datos (conjunto de entrenamiento público)".into(),
            review_status: REVIEW_DOI_VERIFIED.into(),
            license_reuse_status: "ODC-By 1.0 (atribución obligatoria)".into(),
            reuse: Some("Datos públicos bajo ODC-By 1.0, con atribución obligatoria".into()),
        },
        Source {
            id: "src-acc-aha-af-2023".into(),
            title: "2023 ACC/AHA/ACCP/HRS Guideline for the Diagnosis and Management of Atrial Fibrillation"
                .into(),
            kind: Some(SourceKind::Guideline),
            url: "https://doi.org/10.1016/j.jacc.2023.08.017".into(),
            doi: Some("10.1016/j.jacc.2023.08.017".into()),
            year: 2023,
            venue: Some("Journal of the American College of Cardiology (publicación en línea)".into()),
            section: "4.2.2 (según RESOURCES.md; sección no revisada)".into(),
            review_status: REVIEW_DOI_VERIFIED.into(),
            license_reuse_status: "Solo cita y enlace; no se reproduce contenido".into(),
            reuse: Some("Referencia bibliográfica y enlace".into()),
        },
        Source {
            id: "src-esc-af-2024".into(),
            title: "2024 ESC Guidelines for the management of atrial fibrillation".into(),
            kind: Some(SourceKind::Guideline),
            url: "https://doi.org/10.1093/eurheartj/ehae176".into(),
            doi: Some("10.1093/eurheartj/ehae176".into()),
            year: 2024,
            venue: Some("European Heart Journal".into()),
            section: "No especificada (sección no revisada)".into(),
            review_status: REVIEW_DOI_VERIFIED.into(),
            license_reuse_status: "Solo cita y enlace; no se reproduce contenido".into(),
            reuse: Some("Referencia bibliográfica y enlace".into()),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_entries_have_doi_urls_and_unique_ids() {
        let sources = source_catalog();
        let mut ids: Vec<_> = sources.iter().map(|s| s.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), sources.len());
        assert!(sources
            .iter()
            .all(|s| s.url.starts_with("https://doi.org/10.")));
        assert!(sources
            .iter()
            .all(|s| s.review_status == REVIEW_DOI_VERIFIED));
    }
}
