use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

use vitalgraph_exam_ecg::{EcgFeatures, IntegrityMetrics};

use crate::{
    error::{output_error, IngestError},
    extract::Summary,
    reference::RecordClass,
};

pub const FEATURES_HEADER: &str =
    "group_id,label,mean_rr_seconds,sdnn_seconds,rmssd_seconds,coefficient_of_variation,pnn50";
pub const CLASSES_HEADER: &str =
    "group_id,class,quality_score,fit_for_analysis,abstain_reason,noise_ratio";
pub const INTEGRITY_HEADER: &str =
    "group_id,class,n_peaks,duration_s,peak_density_peaks_per_s,peak_span_s,first_20_peak_fraction,last_20_peak_fraction,rr_min_s,rr_max_s,rr_median_s,rr_out_of_range_fraction,local_energy_ratio,split";

pub struct OutputWriter {
    features_path: PathBuf,
    classes_path: PathBuf,
    integrity_path: PathBuf,
    features: BufWriter<File>,
    classes: BufWriter<File>,
    integrity: BufWriter<File>,
}

impl OutputWriter {
    pub fn create(dir: &Path) -> Result<Self, IngestError> {
        fs::create_dir_all(dir).map_err(|source| output_error(dir, source))?;
        let features_path = dir.join("features.csv");
        let classes_path = dir.join("classes.csv");
        let integrity_path = dir.join("integrity.csv");
        let mut features = BufWriter::new(
            File::create(&features_path).map_err(|source| output_error(&features_path, source))?,
        );
        let mut classes = BufWriter::new(
            File::create(&classes_path).map_err(|source| output_error(&classes_path, source))?,
        );
        let mut integrity = BufWriter::new(
            File::create(&integrity_path)
                .map_err(|source| output_error(&integrity_path, source))?,
        );
        writeln!(features, "{FEATURES_HEADER}")
            .map_err(|source| output_error(&features_path, source))?;
        writeln!(classes, "{CLASSES_HEADER}")
            .map_err(|source| output_error(&classes_path, source))?;
        writeln!(integrity, "{INTEGRITY_HEADER}")
            .map_err(|source| output_error(&integrity_path, source))?;
        Ok(Self {
            features_path,
            classes_path,
            integrity_path,
            features,
            classes,
            integrity,
        })
    }

    pub fn write_feature(
        &mut self,
        group_id: &str,
        label: u8,
        features: &EcgFeatures,
    ) -> Result<(), IngestError> {
        let values = [
            features.mean_rr_seconds,
            features.sdnn_seconds,
            features.rmssd_seconds,
            features.coefficient_of_variation,
            features.pnn50,
        ];
        if values.iter().any(Option::is_none) {
            return Err(IngestError::Arguments(
                "no se puede escribir una fila con features faltantes".into(),
            ));
        }
        let values: Vec<String> = values
            .iter()
            .map(|value| value.map_or_else(String::new, |number| number.to_string()))
            .collect();
        writeln!(
            self.features,
            "{},{},{},{},{},{},{}",
            csv_field(group_id),
            label,
            values[0],
            values[1],
            values[2],
            values[3],
            values[4]
        )
        .map_err(|source| output_error(&self.features_path, source))
    }

    pub fn write_class_with_noise_ratio(
        &mut self,
        group_id: &str,
        class: RecordClass,
        quality_score: f32,
        fit_for_analysis: bool,
        abstain_reason: Option<&str>,
        noise_ratio: Option<f32>,
    ) -> Result<(), IngestError> {
        let noise_ratio = noise_ratio.map_or_else(String::new, |value| value.to_string());
        writeln!(
            self.classes,
            "{},{},{quality_score},{fit_for_analysis},{},{}",
            csv_field(group_id),
            class.as_str(),
            csv_field(abstain_reason.unwrap_or_default()),
            noise_ratio
        )
        .map_err(|source| output_error(&self.classes_path, source))
    }

    pub fn write_integrity(
        &mut self,
        group_id: &str,
        class: RecordClass,
        metrics: &IntegrityMetrics,
    ) -> Result<(), IngestError> {
        self.write_integrity_with_split(group_id, class, metrics, None)
    }

    pub fn write_integrity_with_split(
        &mut self,
        group_id: &str,
        class: RecordClass,
        metrics: &IntegrityMetrics,
        split: Option<&str>,
    ) -> Result<(), IngestError> {
        writeln!(
            self.integrity,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            csv_field(group_id),
            class.as_str(),
            metrics.n_peaks,
            metrics.duration_seconds,
            metrics.peak_density_per_second,
            optional(metrics.peak_span_seconds),
            optional(metrics.first_20_peak_fraction),
            optional(metrics.last_20_peak_fraction),
            optional(metrics.rr_min_seconds),
            optional(metrics.rr_max_seconds),
            optional(metrics.rr_median_seconds),
            optional(metrics.rr_out_of_range_fraction),
            optional(metrics.local_energy_ratio),
            csv_field(split.unwrap_or_default()),
        )
        .map_err(|source| output_error(&self.integrity_path, source))
    }

    pub fn write_empty_integrity(
        &mut self,
        group_id: &str,
        class: RecordClass,
    ) -> Result<(), IngestError> {
        writeln!(
            self.integrity,
            "{},{},,,,,,,,,,,,",
            csv_field(group_id),
            class.as_str()
        )
        .map_err(|source| output_error(&self.integrity_path, source))
    }

    pub fn finish(mut self, dir: &Path, summary: &Summary) -> Result<(), IngestError> {
        self.features
            .flush()
            .map_err(|source| output_error(&self.features_path, source))?;
        self.classes
            .flush()
            .map_err(|source| output_error(&self.classes_path, source))?;
        self.integrity
            .flush()
            .map_err(|source| output_error(&self.integrity_path, source))?;
        let summary_path = dir.join("summary.json");
        let file =
            File::create(&summary_path).map_err(|source| output_error(&summary_path, source))?;
        let mut writer = BufWriter::new(file);
        serde_json::to_writer_pretty(&mut writer, summary)?;
        writer
            .write_all(b"\n")
            .map_err(|source| output_error(&summary_path, source))?;
        writer
            .flush()
            .map_err(|source| output_error(&summary_path, source))
    }
}

fn optional(value: Option<f32>) -> String {
    value.map_or_else(String::new, |number| number.to_string())
}

fn csv_field(value: &str) -> String {
    if value
        .chars()
        .any(|character| matches!(character, ',' | '"' | '\n' | '\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}
