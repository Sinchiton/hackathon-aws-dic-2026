use std::{collections::HashSet, fs, path::PathBuf};

use serde::Serialize;
use vitalgraph_exam_ecg::{analyze, AnalysisConfig};

use crate::{
    demo_support::{
        choose, model_score, validate_model, Candidate, DemoCase, ModelSpec, ATTRIBUTION,
    },
    error::IngestError,
    partition::split_records,
    reference::{read_reference, RecordClass},
    wfdb::read_record,
};

#[derive(Clone, Debug)]
pub struct DemoOptions {
    pub dir: PathBuf,
    pub out: PathBuf,
    pub split_source: PathBuf,
    pub model: PathBuf,
    pub seed: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct DemoSummary {
    pub seed: u64,
    pub records: Vec<DemoRecordSummary>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DemoRecordSummary {
    pub case_id: String,
    pub source_record: String,
    pub reference_class: String,
    pub duration_seconds: f32,
    pub n_peaks: usize,
    pub model_score: Option<f64>,
    pub flagged: Option<bool>,
    pub abstain_reason: Option<String>,
}

pub fn select_demo(options: &DemoOptions) -> Result<DemoSummary, IngestError> {
    let references = read_reference(&options.dir.join("REFERENCE.csv"))?;
    let partitions = split_records(&references, &options.split_source, options.seed)?;
    let model: ModelSpec = serde_json::from_str(
        &fs::read_to_string(&options.model)
            .map_err(|source| crate::error::io_error(&options.model, source))?,
    )
    .map_err(IngestError::Json)?;
    validate_model(&model)?;
    let config = AnalysisConfig::default();
    let mut candidates = Vec::new();
    for reference in references
        .into_iter()
        .filter(|reference| partitions.test.contains(&reference.id))
    {
        let record = match read_record(&options.dir, &reference.id) {
            Ok(record) => record,
            Err(_) => continue,
        };
        let analysis = match analyze(&record.signal_mv, record.sampling_hz, &config) {
            Ok(analysis) => analysis,
            Err(_) => continue,
        };
        let score = analysis.quality.fit_for_analysis.then(|| {
            model_score(&analysis.features, &model).expect("modelo y features compatibles")
        });
        let flagged = score.map(|value| value >= model.decision_threshold);
        candidates.push(Candidate {
            reference,
            sampling_hz: record.sampling_hz,
            gain_per_mv: record.gain_per_mv,
            signal_mv: record.signal_mv,
            n_peaks: analysis.r_peaks.len(),
            score,
            flagged,
            abstain_reason: (!analysis.quality.fit_for_analysis)
                .then(|| analysis.quality.abstain_reason.clone().unwrap_or_default()),
        });
    }

    let mut selected = HashSet::new();
    let mut chosen = Vec::new();
    choose(
        &mut chosen,
        &mut selected,
        &candidates,
        "case-af-clean-1",
        1,
        options.seed,
        |candidate| {
            candidate.reference.class == RecordClass::Atrial
                && candidate.n_peaks >= 20
                && candidate.flagged == Some(true)
        },
    )?;
    choose(
        &mut chosen,
        &mut selected,
        &candidates,
        "case-af-clean-2",
        2,
        options.seed,
        |candidate| {
            candidate.reference.class == RecordClass::Atrial
                && candidate.n_peaks >= 20
                && candidate.flagged == Some(true)
        },
    )?;
    for (number, case_id) in [(1, "case-normal-1"), (2, "case-normal-2")] {
        choose(
            &mut chosen,
            &mut selected,
            &candidates,
            case_id,
            10 + number,
            options.seed,
            |candidate| {
                candidate.reference.class == RecordClass::Normal
                    && candidate.n_peaks >= 20
                    && candidate.flagged == Some(false)
            },
        )?;
    }
    choose(
        &mut chosen,
        &mut selected,
        &candidates,
        "case-other-1",
        20,
        options.seed,
        |candidate| {
            candidate.reference.class == RecordClass::Other && candidate.flagged == Some(false)
        },
    )?;
    choose(
        &mut chosen,
        &mut selected,
        &candidates,
        "case-af-false-negative",
        30,
        options.seed,
        |candidate| {
            candidate.reference.class == RecordClass::Atrial
                && candidate.n_peaks >= 20
                && candidate.flagged == Some(false)
        },
    )?;
    choose(
        &mut chosen,
        &mut selected,
        &candidates,
        "case-noisy-demo",
        40,
        options.seed,
        |candidate| {
            candidate.reference.class == RecordClass::Noisy && candidate.abstain_reason.is_some()
        },
    )?;

    fs::create_dir_all(&options.out)
        .map_err(|source| crate::error::output_error(&options.out, source))?;
    let mut summaries = Vec::new();
    for (case_id, index) in chosen {
        let candidate = &candidates[index];
        let case = DemoCase {
            id: &case_id,
            source_record: &candidate.reference.id,
            reference_class: candidate.reference.class.as_str(),
            sampling_hz: candidate.sampling_hz,
            gain_per_mv: candidate.gain_per_mv,
            attribution: ATTRIBUTION,
            signal_mv: &candidate.signal_mv,
        };
        let path = options.out.join(format!("{case_id}.json"));
        let mut bytes = serde_json::to_vec(&case)?;
        bytes.push(b'\n');
        fs::write(&path, bytes).map_err(|source| crate::error::output_error(&path, source))?;
        summaries.push(DemoRecordSummary {
            case_id,
            source_record: candidate.reference.id.clone(),
            reference_class: candidate.reference.class.as_str().into(),
            duration_seconds: candidate.signal_mv.len() as f32 / candidate.sampling_hz,
            n_peaks: candidate.n_peaks,
            model_score: candidate.score,
            flagged: candidate.flagged,
            abstain_reason: candidate.abstain_reason.clone(),
        });
    }
    Ok(DemoSummary {
        seed: options.seed,
        records: summaries,
    })
}
