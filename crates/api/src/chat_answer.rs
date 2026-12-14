use super::protocol::{
    ChatResponse, ModelAnswer, SuggestedAction, MAX_ANSWER_CHARS, MAX_ITEM_CHARS, MAX_LIST_ITEMS,
};
use super::token::TokenFacts;

pub(super) fn validate(answer: ModelAnswer, facts: &TokenFacts) -> Option<ChatResponse> {
    let answer_text = answer.answer.trim();
    if answer_text.is_empty() || contains_unsafe_text(answer_text) {
        return None;
    }
    if facts.abstention.is_some() && contains_abstention_claim(answer_text) {
        return None;
    }
    let evidence_ids = valid_ids(answer.evidence_ids, |id| {
        facts.evidence.iter().any(|fact| fact.id == id)
    });
    let source_ids = valid_ids(answer.source_ids, |id| {
        facts.sources.iter().any(|source| source.id == id)
    });
    let limitations = answer
        .limitations
        .into_iter()
        .filter_map(|item| clean_text(&item))
        .take(MAX_LIST_ITEMS)
        .collect();
    let suggested_action = answer.suggested_action.and_then(|action| {
        if action.r#type == "focus_evidence"
            && facts.evidence.iter().any(|fact| fact.id == action.id)
        {
            Some(SuggestedAction {
                r#type: "focus_evidence",
                id: action.id,
            })
        } else if action.r#type == "open_source"
            && facts.sources.iter().any(|source| source.id == action.id)
        {
            Some(SuggestedAction {
                r#type: "open_source",
                id: action.id,
            })
        } else {
            None
        }
    });
    Some(ChatResponse {
        origin: "bedrock",
        answer: answer_text.chars().take(MAX_ANSWER_CHARS).collect(),
        evidence_ids,
        source_ids,
        limitations,
        suggested_action,
    })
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
