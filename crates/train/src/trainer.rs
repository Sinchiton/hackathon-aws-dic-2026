use std::{fs, path::Path};

use vitalgraph_model::{ModelArtifact, Prediction};

use crate::{
    data::{CsvDataset, Normalization},
    metrics::{evaluate_set, select_threshold, MetricsReport},
    split::split_by_group,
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
    let indices = split_by_group(&dataset.samples, config.seed)?;
    let split = indices.materialize(&dataset.samples);
    let feature_count = dataset.feature_order.len();
    let normalization = Normalization::fit(&split.train, feature_count)?;
    let (coefficients, intercept) = fit_logistic(&split.train, &normalization, config)?;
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
    let threshold = select_threshold(&artifact, &split.valid)?;
    let artifact = artifact.with_decision_threshold(threshold)?;
    let metrics = MetricsReport {
        schema_version: "1.0".into(),
        data_provenance: dataset.data_provenance.clone(),
        seed: config.seed,
        threshold,
        abstention_margin: config.abstention_margin,
        train: evaluate_set(&artifact, &split.train, threshold, config.abstention_margin)?,
        valid: evaluate_set(&artifact, &split.valid, threshold, config.abstention_margin)?,
        test: evaluate_set(&artifact, &split.test, threshold, config.abstention_margin)?,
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
) -> Result<(Vec<f64>, f64), TrainError> {
    let mut coefficients = vec![0.0; normalization.means.len()];
    let mut intercept = 0.0;
    for _ in 0..config.epochs {
        let mut gradient = vec![0.0; coefficients.len()];
        let mut intercept_gradient = 0.0;
        for sample in samples {
            let values = normalization.transform(&sample.features)?;
            let logit = intercept + dot(&coefficients, &values);
            let error = sigmoid(logit) - f64::from(sample.label);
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
    Ok((coefficients, intercept))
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
