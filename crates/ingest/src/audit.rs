use std::{collections::BTreeMap, path::PathBuf};

use vitalgraph_exam_ecg::{analyze, AnalysisConfig};

use crate::{
    error::IngestError,
    extract::{Counts, Summary},
    output::OutputWriter,
    partition::split_records,
    reference::{read_reference, RecordClass},
    wfdb::read_record,
};

#[derive(Clone, Debug)]
pub struct AuditOptions {
    pub dir: PathBuf,
    pub out: PathBuf,
    pub split_source: PathBuf,
    pub seed: u64,
}

pub fn audit(options: &AuditOptions) -> Result<Summary, IngestError> {
    let references = read_reference(&options.dir.join("REFERENCE.csv"))?;
    let partitions = split_records(&references, &options.split_source, options.seed)?;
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
    for reference in references.iter().filter(|reference| {
        partitions.train.contains(&reference.id) || partitions.valid.contains(&reference.id)
    }) {
        let class_key = reference.class.as_str().to_owned();
        summary
            .by_class
            .get_mut(&class_key)
            .ok_or_else(|| IngestError::Arguments("clase no inicializada".into()))?
            .read += 1;
        summary.totals.read += 1;
        match read_record(&options.dir, &reference.id).and_then(|record| {
            analyze(&record.signal_mv, record.sampling_hz, &config)
                .map_err(|error| IngestError::Arguments(format!("análisis rechazado: {error}")))
        }) {
            Ok(analysis) => {
                let split = if partitions.train.contains(&reference.id) {
                    "train"
                } else {
                    "validation"
                };
                output.write_integrity_with_split(
                    &reference.id,
                    reference.class,
                    &analysis.quality.integrity,
                    Some(split),
                )?;
                output.write_class_with_noise_ratio(
                    &reference.id,
                    reference.class,
                    analysis.quality.score,
                    analysis.quality.fit_for_analysis,
                    analysis.quality.abstain_reason.as_deref(),
                    analysis.quality.noise_ratio,
                )?;
                if analysis.quality.fit_for_analysis {
                    summary
                        .by_class
                        .get_mut(&class_key)
                        .expect("clase inicializada")
                        .analyzed += 1;
                    summary.totals.analyzed += 1;
                } else {
                    summary
                        .by_class
                        .get_mut(&class_key)
                        .expect("clase inicializada")
                        .abstained += 1;
                    summary.totals.abstained += 1;
                }
            }
            Err(_) => {
                output.write_empty_integrity(&reference.id, reference.class)?;
                output.write_class_with_noise_ratio(
                    &reference.id,
                    reference.class,
                    0.0,
                    false,
                    Some("Abstención por entrada"),
                    None,
                )?;
                summary
                    .by_class
                    .get_mut(&class_key)
                    .expect("clase inicializada")
                    .abstained += 1;
                summary.totals.abstained += 1;
            }
        }
    }
    output.finish(&options.out, &summary)?;
    Ok(summary)
}
