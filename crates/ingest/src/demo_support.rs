use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use vitalgraph_exam_ecg::EcgFeatures;

use crate::{error::IngestError, reference::ReferenceRecord};

pub(crate) const ATTRIBUTION: &str = "PhysioNet/Computing in Cardiology Challenge 2017 v1.0.0, doi:10.13026/d3hm-sf11, Open Data Commons Attribution License v1.0. Registro público de demostración; no es un dato de paciente identificable ni evidencia de rendimiento.";

#[derive(Clone, Debug)]
pub(crate) struct Candidate {
    pub(crate) reference: ReferenceRecord,
    pub(crate) sampling_hz: f32,
    pub(crate) gain_per_mv: f32,
    pub(crate) signal_mv: Vec<f32>,
    pub(crate) n_peaks: usize,
    pub(crate) score: Option<f64>,
    pub(crate) flagged: Option<bool>,
    pub(crate) abstain_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct ModelSpec {
    pub(crate) feature_order: Vec<String>,
    pub(crate) means: Vec<f64>,
    pub(crate) std_devs: Vec<f64>,
    pub(crate) coefficients: Vec<f64>,
    pub(crate) intercept: f64,
    pub(crate) decision_threshold: f64,
}

#[derive(Serialize)]
pub(crate) struct DemoCase<'a> {
    pub(crate) id: &'a str,
    pub(crate) source_record: &'a str,
    pub(crate) reference_class: &'a str,
    pub(crate) sampling_hz: f32,
    pub(crate) gain_per_mv: f32,
    pub(crate) attribution: &'static str,
    pub(crate) signal_mv: &'a [f32],
}

pub(crate) fn choose<F>(
    chosen: &mut Vec<(String, usize)>,
    selected: &mut HashSet<String>,
    candidates: &[Candidate],
    case_id: &str,
    salt: u64,
    seed: u64,
    predicate: F,
) -> Result<(), IngestError>
where
    F: Fn(&Candidate) -> bool,
{
    let mut indices: Vec<usize> = candidates
        .iter()
        .enumerate()
        .filter(|(_, candidate)| {
            predicate(candidate) && !selected.contains(&candidate.reference.id)
        })
        .map(|(index, _)| index)
        .collect();
    indices.sort_by(|left, right| {
        candidates[*left]
            .reference
            .id
            .cmp(&candidates[*right].reference.id)
    });
    DemoRng::new(seed ^ salt).shuffle(&mut indices);
    let index = indices.into_iter().next().ok_or_else(|| {
        IngestError::Arguments(format!("no hay candidato reproducible para {case_id}"))
    })?;
    selected.insert(candidates[index].reference.id.clone());
    chosen.push((case_id.into(), index));
    Ok(())
}

pub(crate) fn model_score(features: &EcgFeatures, model: &ModelSpec) -> Option<f64> {
    let values = model
        .feature_order
        .iter()
        .map(|name| feature_value(features, name))
        .collect::<Option<Vec<_>>>()?;
    let logit = model.intercept
        + values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                model.coefficients[index] * (value - model.means[index]) / model.std_devs[index]
            })
            .sum::<f64>();
    Some(if logit >= 0.0 {
        1.0 / (1.0 + (-logit).exp())
    } else {
        let exp = logit.exp();
        exp / (1.0 + exp)
    })
}

fn feature_value(features: &EcgFeatures, name: &str) -> Option<f64> {
    match name {
        "mean_rr_seconds" => features.mean_rr_seconds.map(f64::from),
        "sdnn_seconds" => features.sdnn_seconds.map(f64::from),
        "rmssd_seconds" => features.rmssd_seconds.map(f64::from),
        "coefficient_of_variation" => features.coefficient_of_variation.map(f64::from),
        "pnn50" => features.pnn50.map(f64::from),
        _ => None,
    }
}

pub(crate) fn validate_model(model: &ModelSpec) -> Result<(), IngestError> {
    let length = model.feature_order.len();
    if length == 0
        || model.means.len() != length
        || model.std_devs.len() != length
        || model.coefficients.len() != length
        || model
            .std_devs
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        || !model.decision_threshold.is_finite()
    {
        return Err(IngestError::Arguments(
            "artefacto de modelo inválido".into(),
        ));
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct DemoRng(u64);

impl DemoRng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    fn shuffle<T>(mut self, values: &mut [T]) {
        for index in (1..values.len()).rev() {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            values.swap(index, (self.0 as usize) % (index + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::RecordClass;

    fn candidate(id: &str) -> Candidate {
        Candidate {
            reference: ReferenceRecord {
                id: id.into(),
                class: RecordClass::Atrial,
            },
            sampling_hz: 300.0,
            gain_per_mv: 1_000.0,
            signal_mv: vec![0.0; 32],
            n_peaks: 20,
            score: Some(0.9),
            flagged: Some(true),
            abstain_reason: None,
        }
    }

    #[test]
    fn same_seed_selects_the_same_demo_candidate() {
        let candidates = vec![
            candidate("A00003"),
            candidate("A00001"),
            candidate("A00002"),
        ];
        let mut selected_first = HashSet::new();
        let mut chosen_first = Vec::new();
        choose(
            &mut chosen_first,
            &mut selected_first,
            &candidates,
            "case-af-clean-1",
            1,
            42,
            |candidate| candidate.reference.class == RecordClass::Atrial,
        )
        .expect("primer candidato");
        let mut selected_second = HashSet::new();
        let mut chosen_second = Vec::new();
        choose(
            &mut chosen_second,
            &mut selected_second,
            &candidates,
            "case-af-clean-1",
            1,
            42,
            |candidate| candidate.reference.class == RecordClass::Atrial,
        )
        .expect("segundo candidato");
        assert_eq!(chosen_first, chosen_second);
    }
}
