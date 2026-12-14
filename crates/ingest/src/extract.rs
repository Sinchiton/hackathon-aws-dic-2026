use std::{collections::BTreeMap, path::PathBuf};

use serde::Serialize;
use vitalgraph_exam_ecg::{analyze, AnalysisConfig, EcgAnalysis, EcgFeatures};

use crate::{
    error::IngestError,
    output::OutputWriter,
    reference::{read_reference, RecordClass, ReferenceRecord},
    wfdb::read_record,
};

#[derive(Clone, Debug)]
pub struct ExtractOptions {
    pub dir: PathBuf,
    pub out: PathBuf,
    pub limit: Option<usize>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Counts {
    pub read: usize,
    pub analyzed: usize,
    pub abstained: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Summary {
    pub by_class: BTreeMap<String, Counts>,
    pub totals: Counts,
}

pub fn extract(options: &ExtractOptions) -> Result<Summary, IngestError> {
    let references = read_reference(&options.dir.join("REFERENCE.csv"))?;
    let mut summary = Summary {
        by_class: BTreeMap::new(),
        totals: Counts::default(),
    };
    for class in [
        RecordClass::Normal,
        RecordClass::Atrial,
        RecordClass::Other,
        RecordClass::Noisy,
    ] {
        summary
            .by_class
            .insert(class.as_str().to_owned(), Counts::default());
    }
    let mut output = OutputWriter::create(&options.out)?;
    let config = AnalysisConfig::default();
    let selected = references.iter().take(options.limit.unwrap_or(usize::MAX));
    for reference in selected {
        process_reference(reference, options, &config, &mut output, &mut summary)?;
    }
    output.finish(&options.out, &summary)?;
    Ok(summary)
}

fn process_reference(
    reference: &ReferenceRecord,
    options: &ExtractOptions,
    config: &AnalysisConfig,
    output: &mut OutputWriter,
    summary: &mut Summary,
) -> Result<(), IngestError> {
    let class_key = reference.class.as_str().to_owned();
    let result = read_record(&options.dir, &reference.id).and_then(|record| {
        analyze(&record.signal_mv, record.sampling_hz, config)
            .map_err(|error| IngestError::Arguments(format!("análisis rechazado: {error}")))
    });
    increment_count(summary, &class_key, CountKind::Read)?;
    summary.totals.read += 1;
    match result {
        Ok(analysis) => {
            output.write_integrity(&reference.id, reference.class, &analysis.quality.integrity)?;
            if analysis_is_usable(&analysis) {
                output.write_feature(
                    &reference.id,
                    label_for(reference.class),
                    &analysis.features,
                )?;
                output.write_class_with_noise_ratio(
                    &reference.id,
                    reference.class,
                    analysis.quality.score,
                    true,
                    None,
                    analysis.quality.noise_ratio,
                )?;
                increment_count(summary, &class_key, CountKind::Analyzed)?;
                summary.totals.analyzed += 1;
            } else {
                let reason = analysis
                    .quality
                    .abstain_reason
                    .as_deref()
                    .unwrap_or("Abstención: faltan features requeridas para análisis.");
                write_abstention(
                    output,
                    reference,
                    analysis.quality.score,
                    reason,
                    analysis.quality.noise_ratio,
                )?;
                increment_count(summary, &class_key, CountKind::Abstained)?;
                summary.totals.abstained += 1;
            }
        }
        Err(error) => {
            output.write_empty_integrity(&reference.id, reference.class)?;
            let reason = format!("Abstención por entrada: {error}");
            write_abstention(output, reference, 0.0, &reason, None)?;
            increment_count(summary, &class_key, CountKind::Abstained)?;
            summary.totals.abstained += 1;
        }
    }
    Ok(())
}

fn write_abstention(
    output: &mut OutputWriter,
    reference: &ReferenceRecord,
    score: f32,
    reason: &str,
    noise_ratio: Option<f32>,
) -> Result<(), IngestError> {
    output.write_class_with_noise_ratio(
        &reference.id,
        reference.class,
        score,
        false,
        Some(reason),
        noise_ratio,
    )?;
    Ok(())
}

enum CountKind {
    Read,
    Analyzed,
    Abstained,
}

fn increment_count(
    summary: &mut Summary,
    class_key: &str,
    kind: CountKind,
) -> Result<(), IngestError> {
    let counts = summary
        .by_class
        .get_mut(class_key)
        .ok_or_else(|| IngestError::Arguments(format!("clase no inicializada: {class_key}")))?;
    match kind {
        CountKind::Read => counts.read += 1,
        CountKind::Analyzed => counts.analyzed += 1,
        CountKind::Abstained => counts.abstained += 1,
    }
    Ok(())
}

fn analysis_is_usable(analysis: &EcgAnalysis) -> bool {
    analysis.quality.fit_for_analysis && features_are_complete(&analysis.features)
}

fn features_are_complete(features: &EcgFeatures) -> bool {
    [
        features.mean_rr_seconds,
        features.sdnn_seconds,
        features.rmssd_seconds,
        features.coefficient_of_variation,
        features.pnn50,
    ]
    .iter()
    .all(Option::is_some)
}

fn label_for(class: RecordClass) -> u8 {
    u8::from(class == RecordClass::Atrial)
}
