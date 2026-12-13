use std::collections::BTreeSet;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GroupPartitions {
    pub train: BTreeSet<String>,
    pub valid: BTreeSet<String>,
    pub test: BTreeSet<String>,
}

#[derive(Debug, Clone)]
struct Group {
    id: String,
    indices: Vec<usize>,
    has_negative: bool,
    has_positive: bool,
}

pub fn split_by_group(samples: &[Sample], seed: u64) -> Result<SplitIndices, TrainError> {
    Ok(split_by_group_with_extra_groups(samples, &[], seed)?.0)
}

pub(crate) fn split_by_group_with_extra_groups(
    samples: &[Sample],
    extra_group_ids: &[String],
    seed: u64,
) -> Result<(SplitIndices, GroupPartitions), TrainError> {
    let groups = collect_groups(samples, extra_group_ids);
    if groups.len() < 3 {
        return Err(TrainError::InvalidDataset(
            "se necesitan al menos tres grupos para train/valid/test".into(),
        ));
    }
    let negative_groups = groups.iter().filter(|group| group.has_negative).count();
    let positive_groups = groups.iter().filter(|group| group.has_positive).count();
    if negative_groups < 3 || positive_groups < 3 {
        return Err(TrainError::InvalidDataset(
            "no es posible estratificar: cada clase necesita al menos tres grupos sin separarlos"
                .into(),
        ));
    }

    let require_two_groups = groups.len() >= 6;
    let (train_count, valid_count) = group_counts(groups.len(), require_two_groups)?;
    let mut rng = SimpleRng::new(seed);
    for _ in 0..256 {
        let mut shuffled = groups.clone();
        rng.shuffle(&mut shuffled);
        let split = build_split(&shuffled, train_count, valid_count);
        if has_both_classes(&split.train, samples)
            && has_both_classes(&split.valid, samples)
            && has_both_classes(&split.test, samples)
        {
            let partitions = GroupPartitions {
                train: shuffled[..train_count]
                    .iter()
                    .map(|group| group.id.clone())
                    .collect(),
                valid: shuffled[train_count..train_count + valid_count]
                    .iter()
                    .map(|group| group.id.clone())
                    .collect(),
                test: shuffled[train_count + valid_count..]
                    .iter()
                    .map(|group| group.id.clone())
                    .collect(),
            };
            return Ok((split, partitions));
        }
    }
    Err(TrainError::InvalidDataset(
        "no se pudo obtener train/valid/test con ambas clases manteniendo los grupos juntos".into(),
    ))
}

fn collect_groups(samples: &[Sample], extra_group_ids: &[String]) -> Vec<Group> {
    let mut groups = Vec::new();
    for (index, sample) in samples.iter().enumerate() {
        if let Some(group) = groups
            .iter_mut()
            .find(|group: &&mut Group| group.id == sample.group_id)
        {
            group.indices.push(index);
            group.has_negative |= sample.label == 0;
            group.has_positive |= sample.label == 1;
        } else {
            groups.push(Group {
                id: sample.group_id.clone(),
                indices: vec![index],
                has_negative: sample.label == 0,
                has_positive: sample.label == 1,
            });
        }
    }
    for group_id in extra_group_ids {
        if !groups.iter().any(|group| group.id == *group_id) {
            groups.push(Group {
                id: group_id.clone(),
                indices: Vec::new(),
                has_negative: false,
                has_positive: false,
            });
        }
    }
    groups
}

fn group_counts(total: usize, require_two_groups: bool) -> Result<(usize, usize), TrainError> {
    let mut train = (total * 60 / 100).max(1);
    let mut valid = (total * 20 / 100).max(1);
    let mut test = total - train - valid;
    if test == 0 {
        test = 1;
        train = train.saturating_sub(1);
    }
    if require_two_groups {
        while valid < 2 && train > 1 {
            train -= 1;
            valid += 1;
        }
        while test < 2 && train > 1 {
            train -= 1;
            test += 1;
        }
    }
    if train == 0 || valid == 0 || test == 0 || train + valid + test != total {
        return Err(TrainError::InvalidDataset(
            "el split no puede formar tres conjuntos no vacíos".into(),
        ));
    }
    Ok((train, valid))
}

fn build_split(groups: &[Group], train_count: usize, valid_count: usize) -> SplitIndices {
    let mut split = SplitIndices {
        train: Vec::new(),
        valid: Vec::new(),
        test: Vec::new(),
    };
    let test_start = train_count + valid_count;
    for (group_index, group) in groups.iter().enumerate() {
        let destination = if group_index < train_count {
            &mut split.train
        } else if group_index < test_start {
            &mut split.valid
        } else {
            &mut split.test
        };
        destination.extend(&group.indices);
    }
    split
}

fn has_both_classes(indices: &[usize], samples: &[Sample]) -> bool {
    let has_negative = indices.iter().any(|&index| samples[index].label == 0);
    let has_positive = indices.iter().any(|&index| samples[index].label == 1);
    has_negative && has_positive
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
