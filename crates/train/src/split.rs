use crate::{Sample, TrainError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitIndices {
    pub train: Vec<usize>,
    pub valid: Vec<usize>,
    pub test: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DatasetSplit {
    pub train: Vec<Sample>,
    pub valid: Vec<Sample>,
    pub test: Vec<Sample>,
}

pub fn split_by_group(samples: &[Sample], seed: u64) -> Result<SplitIndices, TrainError> {
    let mut groups = Vec::<String>::new();
    for sample in samples {
        if !groups.iter().any(|group| group == &sample.group_id) {
            groups.push(sample.group_id.clone());
        }
    }
    if groups.len() < 3 {
        return Err(TrainError::InvalidDataset(
            "se necesitan al menos tres grupos para train/valid/test".into(),
        ));
    }
    SimpleRng::new(seed).shuffle(&mut groups);
    let train_groups = (groups.len() * 60 / 100).max(1);
    let valid_groups = (groups.len() * 20 / 100).max(1);
    let test_start = (train_groups + valid_groups).min(groups.len() - 1);
    let valid_start = train_groups.min(test_start - 1);
    let train_set = &groups[..valid_start];
    let valid_set = &groups[valid_start..test_start];
    let test_set = &groups[test_start..];
    if train_set.is_empty() || valid_set.is_empty() || test_set.is_empty() {
        return Err(TrainError::InvalidDataset(
            "el split produjo un conjunto vacío".into(),
        ));
    }
    let mut split = SplitIndices {
        train: Vec::new(),
        valid: Vec::new(),
        test: Vec::new(),
    };
    for (index, sample) in samples.iter().enumerate() {
        if train_set.iter().any(|group| group == &sample.group_id) {
            split.train.push(index);
        } else if valid_set.iter().any(|group| group == &sample.group_id) {
            split.valid.push(index);
        } else if test_set.iter().any(|group| group == &sample.group_id) {
            split.test.push(index);
        }
    }
    Ok(split)
}

impl SplitIndices {
    pub fn materialize(&self, samples: &[Sample]) -> DatasetSplit {
        DatasetSplit {
            train: self
                .train
                .iter()
                .map(|&index| samples[index].clone())
                .collect(),
            valid: self
                .valid
                .iter()
                .map(|&index| samples[index].clone())
                .collect(),
            test: self
                .test
                .iter()
                .map(|&index| samples[index].clone())
                .collect(),
        }
    }
}

#[derive(Debug, Clone)]
struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.state
    }

    fn shuffle<T>(&mut self, values: &mut [T]) {
        for index in (1..values.len()).rev() {
            let other = (self.next_u64() as usize) % (index + 1);
            values.swap(index, other);
        }
    }
}
