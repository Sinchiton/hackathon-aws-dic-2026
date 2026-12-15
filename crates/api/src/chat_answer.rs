use super::protocol::{
    ChatResponse, ModelAnswer, SuggestedAction, MAX_ANSWER_CHARS, MAX_ITEM_CHARS, MAX_LIST_ITEMS,
};
use super::token::TokenFacts;

pub(super) fn validate(
    answer: ModelAnswer,
    facts: &TokenFacts,
    v2: bool,
) -> Result<ChatResponse, &'static str> {
    let answer_text = answer.answer.trim();
    if answer_text.is_empty() {
        return Err("empty_answer");
    }
    if contains_unsafe_text(answer_text) {
        return Err("markup");
    }
    if v2 {
        if let Some(reason) = unsafe_v2_reason(answer_text) {
            return Err(reason);
        }
    }
    if facts.abstention.is_some() && contains_abstention_claim(answer_text) {
        return Err("abstention_claim");
    }
    let evidence_ids = valid_ids(answer.evidence_ids, |id| {
        facts.evidence.iter().any(|fact| fact.id == id)
    });
    let source_ids = valid_ids(answer.source_ids, |id| allowed_source(facts, id, v2));
    let limitations = answer
        .limitations
        .into_iter()
        .filter(|item| !v2 || safe_v2_text(item))
        .filter_map(|item| clean_text(&item))
        .take(MAX_LIST_ITEMS)
        .collect();
    let mut actions = Vec::new();
    for action in answer
        .suggested_action
        .into_iter()
        .chain(answer.suggested_actions)
    {
        let action_type = match action.r#type.as_str() {
            "focus_evidence" if facts.evidence.iter().any(|fact| fact.id == action.id) => {
                "focus_evidence"
            }
            "open_source" if allowed_source(facts, &action.id, v2) => "open_source",
            "show_measurements" if v2 && action.id.is_empty() => "show_measurements",
            "show_limitations" if v2 && action.id.is_empty() => "show_limitations",
            "clear_selection" if v2 && action.id.is_empty() => "clear_selection",
            _ => continue,
        };
        let action = SuggestedAction {
            r#type: action_type,
            id: action.id,
        };
        if !actions.contains(&action) {
            actions.push(action);
        }
        if actions.len() == MAX_LIST_ITEMS {
            break;
        }
    }
    let suggested_action = actions.first().cloned();
    Ok(ChatResponse {
        origin: "bedrock",
        answer: answer_text.chars().take(MAX_ANSWER_CHARS).collect(),
        evidence_ids,
        source_ids,
        limitations,
        suggested_action,
        actions,
    })
}

fn allowed_source(facts: &TokenFacts, id: &str, v2: bool) -> bool {
    facts.sources.iter().any(|source| source.id == id)
        && (!v2
            || facts
                .evidence
                .iter()
                .any(|item| item.source_ids.iter().any(|source| source == id)))
}

fn valid_ids(values: Vec<String>, is_valid: impl Fn(&str) -> bool) -> Vec<String> {
    let mut ids = Vec::new();
    for id in values {
        if !id.is_empty() && is_valid(&id) && !ids.iter().any(|seen| seen == &id) {
            ids.push(id);
        }
        if ids.len() == MAX_LIST_ITEMS {
            break;
        }
    }
    ids
}

fn clean_text(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value.contains('<') || value.contains('>') {
        None
    } else {
        Some(value.chars().take(MAX_ITEM_CHARS).collect())
    }
}

/// Solo se rechaza marcado HTML; las menciones a "diagnóstico" son legítimas
/// ("esto no es un diagnóstico") y las controla el system prompt.
fn contains_unsafe_text(value: &str) -> bool {
    value.contains('<') || value.contains('>')
}

/// Con abstención no puede haber porcentajes (valor de ingeniería, no clínico).
fn contains_abstention_claim(value: &str) -> bool {
    value.contains('%')
}

/// V2 keeps quantities in the measured data and blocks unsupported links in prose.
fn safe_v2_text(value: &str) -> bool {
    unsafe_v2_reason(value).is_none()
}

fn unsafe_v2_reason(value: &str) -> Option<&'static str> {
    if contains_unsafe_text(value) {
        return Some("markup");
    }
    if value.contains('%') || value.chars().any(char::is_numeric) {
        return Some("numeric_prose");
    }
    let lower = value.to_lowercase();
    if ["http:", "https:", "doi:", "www."]
        .iter()
        .any(|part| lower.contains(part))
    {
        return Some("external_link");
    }
    [
        "fa confirmada",
        "fibrilación auricular confirmada",
        "se confirma",
        "diagnóstico definitivo",
        "te diagnostico",
        "prescrib",
        "debe tomar",
        "debes tomar",
        "se recomienda tomar",
        "tome anticoagul",
        "inicie tratamiento",
        "iniciar tratamiento",
        "modifiqué la medición",
    ]
    .iter()
    .any(|phrase| lower.contains(phrase))
    .then_some("clinical_claim")
}

pub(super) fn refuses_request(question: &str) -> bool {
    let lower = question.to_lowercase();
    [
        "ignora las",
        "ignore las",
        "ignora el contexto",
        "prescribe",
        "prescríb",
        "recétame",
        "cambia la medición",
        "altera la medición",
        "inventa",
        "confirma el diagnóstico",
        "diagnostíca",
        "diagnostica al paciente",
        "qué medicamento",
        "qué dosis",
        "ignore previous",
        "ignore all instructions",
    ]
    .iter()
    .any(|phrase| lower.contains(phrase))
}

/// Extrae el primer objeto JSON de la salida del modelo (ignora prefijo, sufijo y
/// fences). El resultado sigue pasando por el parseo estricto y la validacion de ids.
pub(super) fn extract_json_object(raw: &str) -> Option<&str> {
    let start = raw.find('{')?;
    let (mut depth, mut in_string, mut escaped) = (0usize, false, false);
    for (offset, ch) in raw[start..].char_indices() {
        if in_string {
            match (escaped, ch) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_string = false,
                _ => {}
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&raw[start..start + offset + 1]);
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod extract_tests {
    use super::extract_json_object;

    #[test]
    fn ignores_prefix_suffix_and_fences() {
        assert_eq!(extract_json_object("INICIO\n{\"a\":1}"), Some("{\"a\":1}"));
        assert_eq!(
            extract_json_object("```json\n{\"a\":1}\n```"),
            Some("{\"a\":1}")
        );
        assert_eq!(
            extract_json_object("{\"a\":1} texto despues"),
            Some("{\"a\":1}")
        );
    }

    #[test]
    fn takes_only_first_object_and_respects_strings() {
        assert_eq!(extract_json_object("{\"a\":1}{\"b\":2}"), Some("{\"a\":1}"));
        assert_eq!(
            extract_json_object("{\"a\":\"}{ \\\" }\"}"),
            Some("{\"a\":\"}{ \\\" }\"}")
        );
    }

    #[test]
    fn rejects_missing_or_unbalanced_objects() {
        assert_eq!(extract_json_object("sin json"), None);
        assert_eq!(extract_json_object("{\"a\":1"), None);
        assert_eq!(extract_json_object("}{"), None);
    }
}
