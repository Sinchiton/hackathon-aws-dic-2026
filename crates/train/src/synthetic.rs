use crate::TrainError;

#[derive(Debug, Clone, PartialEq)]
pub struct SyntheticConfig {
    pub groups: usize,
    pub rows_per_group: usize,
    pub seed: u64,
    pub feature_order: Vec<String>,
}

impl Default for SyntheticConfig {
    fn default() -> Self {
        Self {
            groups: 12,
            rows_per_group: 8,
            seed: 7,
            feature_order: vec!["feature_a".into(), "feature_b".into()],
        }
    }
}

pub fn generate_synthetic_csv(config: &SyntheticConfig) -> Result<String, TrainError> {
    if config.groups < 3 || config.rows_per_group == 0 || config.feature_order.len() < 2 {
        return Err(TrainError::InvalidConfig(
            "el dataset sintético requiere tres grupos, filas y dos features".into(),
        ));
    }
    if config.feature_order.iter().any(|name| name.is_empty()) {
        return Err(TrainError::InvalidConfig(
            "feature_order contiene un nombre vacío".into(),
        ));
    }
    let mut rng = SyntheticRng::new(config.seed);
    let mut csv = format!("group_id,label,{}\n", config.feature_order.join(","));
    for group in 0..config.groups {
        for row in 0..config.rows_per_group {
            let first = rng.unit() * 2.0 - 1.0;
            let second = (row as f64 / config.rows_per_group as f64) * 2.0 - 1.0;
            let noise = rng.unit() * 0.6 - 0.3;
            let label = u8::from(first + second * 0.8 + noise > 0.0);
            let mut values = vec![first, second];
            values.extend((2..config.feature_order.len()).map(|_| rng.unit() * 2.0 - 1.0));
            let formatted = values
                .iter()
                .map(|value| format!("{:.8}", value))
                .collect::<Vec<_>>()
                .join(",");
            csv.push_str(&format!(
                "synthetic-group-{},{},{}\n",
                group, label, formatted
            ));
        }
    }
    Ok(csv)
}

#[derive(Debug, Clone)]
struct SyntheticRng {
    state: u64,
}

impl SyntheticRng {
    fn new(seed: u64) -> Self {
        Self { state: seed | 1 }
    }

    fn unit(&mut self) -> f64 {
        self.state = self
            .state
            .wrapping_mul(2_862_933_555_777_941_757)
            .wrapping_add(3_037_000_493);
        (self.state >> 11) as f64 / (1_u64 << 53) as f64
    }
}
