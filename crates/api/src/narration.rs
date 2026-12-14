use vitalgraph_evidence::{EvidenceReport, NarrationOrigin, Narrator, TemplateNarrator};

const MAX_NARRATIVE_CHARS: usize = 2_000;

pub fn safe_narrate(
    narrator: &(dyn Narrator + Send + Sync),
    report: &EvidenceReport,
) -> (String, NarrationOrigin) {
    let (candidate, origin) = narrator.narrate_with_origin(report);
    if acceptable(&candidate) {
        (
            candidate.chars().take(MAX_NARRATIVE_CHARS).collect(),
            origin,
        )
    } else {
        (TemplateNarrator.narrate(report), NarrationOrigin::Template)
    }
}

fn acceptable(candidate: &str) -> bool {
    if candidate.trim().is_empty() || candidate.contains('<') || candidate.contains('>') {
        return false;
    }
    let normalized = candidate.to_lowercase();
    !["diagnos", "diagnóst", "tratamient", "treatment"]
        .iter()
        .any(|term| normalized.contains(term))
}

#[cfg(test)]
mod tests {
    use super::acceptable;

    #[test]
    fn rejects_untrusted_clinical_or_html_text() {
        assert!(!acceptable("diagnóstico confirmado"));
        assert!(!acceptable("<p>texto</p>"));
        assert!(acceptable("Resumen basado en hechos."));
    }
}
