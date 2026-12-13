use std::{fs, path::Path};

use vitalgraph_model::{ModelArtifact, Prediction};

use crate::{
    class_metrics::evaluate_classes,
    data::{CsvDataset, Normalization},
    metrics::{
        evaluate_set_with_annotations, select_threshold, select_threshold_with_annotations,
        threshold_curve, ClassWeighting, LabelAssistedEvaluation, MetricsReport,
        TRAINING_DISCLAIMER,
    },
    quality_eval::evaluate_quality_gate,
    split::split_by_group_with_extra_groups,
    TrainError,
};

#[derive(Debug, Clone, PartialEq)]
pub struct TrainConfig {
    pub seed: u64,
    pub learning_rate: f64,
    pub l2: f64,
    pub epochs: usize,
    pub abstention_margin: Option<f64>,
    pub schema_version: String,
    pub model_id: String,
    pub model_version: String,
    pub target: String,
    pub classes: Vec<String>,
}

impl Default for TrainConfig {
    fn default() -> Self {
        Self {
            seed: 42,
            learning_rate: 0.1,
            l2: 0.01,
            epochs: 500,
            abstention_margin: None,
            schema_version: vitalgraph_model::MODEL_SCHEMA_VERSION.into(),
            model_id: "vitalgraph-logistic-local".into(),
            model_version: "0.1.0".into(),
            target: "target".into(),
            classes: vec!["negative".into(), "positive".into()],
        }
    }
}

#[derive(Debug, Clone)]
pub struct TrainedModel {
    pub artifact: ModelArtifact,
    pub metrics: MetricsReport,
    pub normalization: Normalization,
}

impl TrainedModel {
    pub fn predict(&self, features: &[f64]) -> Result<Prediction, TrainError> {
        Ok(self.artifact.predict(features)?)
    }

    pub fn write_outputs(&self, output: &Path) -> Result<(), TrainError> {
        fs::create_dir_all(output)?;
        fs::write(
            output.join("model.json"),
            serde_json::to_string_pretty(&self.artifact)?,
        )?;
        fs::write(
            output.join("metrics.json"),
            serde_json::to_string_pretty(&self.metrics)?,
        )?;
        Ok(())
    }
}

pub fn train(dataset: &CsvDataset, config: &TrainConfig) -> Result<TrainedModel, TrainError> {
    validate_config(config, dataset.samples.len())?;
    let extra_groups = dataset
        .class_records
        .iter()
        .map(|record| record.group_id.clone())
        .collect::<Vec<_>>();
    let (indices, partitions) =
        split_by_group_with_extra_groups(&dataset.samples, &extra_groups, config.seed)?;
    let split = indices.materialize(&dataset.samples);
    let feature_count = dataset.feature_order.len();
    let normalization = Normalization::fit(&split.train, feature_count)?;
    let ((coefficients, intercept), class_weighting) =
        fit_logistic(&split.train, &normalization, config)?;
    let artifact = ModelArtifact::new(
        config.schema_version.clone(),
        config.model_id.clone(),
        config.model_version.clone(),
        dataset.feature_order.clone(),
        config.target.clone(),
        config.classes.clone(),
        normalization.means.clone(),
        normalization.std_devs.clone(),
        coefficients,
        intercept,
    )?;
    let threshold = if dataset.class_records.is_empty() {
        select_threshold(&artifact, &split.valid)?
    } else {
        select_threshold_with_annotations(&artifact, &split.valid, &dataset.class_records)?
    };
    let artifact = artifact.with_decision_threshold(threshold)?;
    let train = evaluate_set_with_annotations(
        &artifact,
        &split.train,
        &dataset.class_records,
        &partitions.train,
        threshold,
        config.abstention_margin,
        false,
    )?;
    let valid = evaluate_set_with_annotations(
        &artifact,
        &split.valid,
        &dataset.class_records,
        &partitions.valid,
        threshold,
        config.abstention_margin,
        false,
    )?;
    let test = evaluate_set_with_annotations(
        &artifact,
        &split.test,
        &dataset.class_records,
        &partitions.test,
        threshold,
        config.abstention_margin,
        false,
    )?;
    let label_assisted = LabelAssistedEvaluation {
        abstention_source: "label_assisted".into(),
        train: evaluate_set_with_annotations(
            &artifact,
            &split.train,
            &dataset.class_records,
            &partitions.train,
            threshold,
            config.abstention_margin,
            true,
        )?,
        valid: evaluate_set_with_annotations(
            &artifact,
            &split.valid,
            &dataset.class_records,
            &partitions.valid,
            threshold,
            config.abstention_margin,
            true,
        )?,
        test: evaluate_set_with_annotations(
            &artifact,
            &split.test,
            &dataset.class_records,
            &partitions.test,
            threshold,
            config.abstention_margin,
            true,
        )?,
    };
    let metrics = MetricsReport {
        schema_version: "1.2".into(),
        data_provenance: dataset.data_provenance.clone(),
        seed: config.seed,
        threshold,
        abstention_margin: config.abstention_margin,
        class_weighting,
        train,
        valid,
        test,
        test_class_metrics: evaluate_classes(
            &artifact,
            &split.test,
            &dataset.class_records,
            &partitions.test,
            threshold,
            config.abstention_margin,
            false,
        )?,
        label_assisted,
        quality_gate_eval: evaluate_quality_gate(
            &artifact,
            &split.test,
            &dataset.class_records,
            &partitions.test,
            threshold,
            config.abstention_margin,
        )?,
        threshold_curve: threshold_curve(&artifact, &split.test)?,
        abstention_policy: "vista principal: quality_gate sin usar la etiqueta; label_assisted se reporta aparte; abstenciones no son diagnóstico".into(),
        disclaimer: TRAINING_DISCLAIMER.into(),
    };
    Ok(TrainedModel {
        artifact,
        metrics,
        normalization,
    })
}

fn validate_config(config: &TrainConfig, sample_count: usize) -> Result<(), TrainError> {
    if sample_count == 0 || config.epochs == 0 {
        return Err(TrainError::InvalidConfig(
            "dataset y epochs deben ser no vacíos".into(),
        ));
    }
    if !config.learning_rate.is_finite() || config.learning_rate <= 0.0 {
        return Err(TrainError::InvalidConfig(
            "learning_rate debe ser positivo y finito".into(),
        ));
    }
    if !config.l2.is_finite() || config.l2 < 0.0 {
        return Err(TrainError::InvalidConfig(
            "l2 debe ser no negativo y finito".into(),
        ));
    }
    if config.classes.len() != 2 {
        return Err(TrainError::InvalidConfig(
            "classes debe tener dos clases".into(),
        ));
    }
    if config
        .abstention_margin
        .is_some_and(|margin| !margin.is_finite() || margin < 0.0)
    {
        return Err(TrainError::InvalidConfig(
            "abstention_margin debe ser no negativo y finito".into(),
        ));
    }
    Ok(())
}

fn fit_logistic(
    samples: &[crate::Sample],
    normalization: &Normalization,
    config: &TrainConfig,
) -> Result<((Vec<f64>, f64), ClassWeighting), TrainError> {
    let mut coefficients = vec![0.0; normalization.means.len()];
    let mut intercept = 0.0;
    let positive_count = samples.iter().filter(|sample| sample.label == 1).count();
    let negative_count = samples.len() - positive_count;
    if positive_count == 0 || negative_count == 0 {
        return Err(TrainError::InvalidDataset(
            "train necesita ambas clases para class_weight".into(),
        ));
    }
    let total = samples.len() as f64;
    let weighting = ClassWeighting {
        strategy: "balanced_by_train_class_frequency".into(),
        negative: total / (2.0 * negative_count as f64),
        positive: total / (2.0 * positive_count as f64),
    };
    for _ in 0..config.epochs {
        let mut gradient = vec![0.0; coefficients.len()];
        let mut intercept_gradient = 0.0;
        for sample in samples {
            let values = normalization.transform(&sample.features)?;
            let logit = intercept + dot(&coefficients, &values);
            let class_weight = if sample.label == 1 {
                weighting.positive
            } else {
                weighting.negative
            };
            let error = (sigmoid(logit) - f64::from(sample.label)) * class_weight;
            intercept_gradient += error;
            for (gradient_value, (weight, value)) in
                gradient.iter_mut().zip(coefficients.iter().zip(values))
            {
                *gradient_value += error * value + config.l2 * weight;
            }
        }
        let scale = 1.0 / samples.len() as f64;
        intercept -= config.learning_rate * intercept_gradient * scale;
        for (weight, gradient_value) in coefficients.iter_mut().zip(gradient) {
            *weight -= config.learning_rate * gradient_value * scale;
        }
    }
    Ok(((coefficients, intercept), weighting))
}

fn dot(left: &[f64], right: &[f64]) -> f64 {
    left.iter().zip(right).map(|(a, b)| a * b).sum()
}

fn sigmoid(logit: f64) -> f64 {
    if logit >= 0.0 {
        1.0 / (1.0 + (-logit).exp())
    } else {
        let exp = logit.exp();
        exp / (1.0 + exp)
    }
}
