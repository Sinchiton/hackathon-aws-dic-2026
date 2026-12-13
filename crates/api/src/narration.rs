use vitalgraph_evidence::{EvidenceReport, Narrator, TemplateNarrator};

const MAX_NARRATIVE_CHARS: usize = 2_000;

pub fn safe_narrate(narrator: &(dyn Narrator + Send + Sync), report: &EvidenceReport) -> String {
    let fallback = TemplateNarrator.narrate(report);
    let candidate = narrator.narrate(report);
    if acceptable(&candidate) {
        candidate.chars().take(MAX_NARRATIVE_CHARS).collect()
    } else {
        fallback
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
