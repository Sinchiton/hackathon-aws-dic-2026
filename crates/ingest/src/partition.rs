use std::{collections::HashSet, fs, path::Path};

use crate::{error::io_error, reference::ReferenceRecord, IngestError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecordPartitions {
    pub train: HashSet<String>,
    pub valid: HashSet<String>,
    pub test: HashSet<String>,
}

pub(crate) fn split_records(
    references: &[ReferenceRecord],
    source_dir: &Path,
    seed: u64,
) -> Result<RecordPartitions, IngestError> {
    let feature_ids = csv_ids(&source_dir.join("features.csv"))?;
    let class_ids = csv_ids(&source_dir.join("classes.csv"))?;
    let reference_ids: HashSet<&str> = references.iter().map(|record| record.id.as_str()).collect();
    let mut ordered = feature_ids
        .into_iter()
        .filter(|id| reference_ids.contains(id.as_str()))
        .collect::<Vec<_>>();
    for id in class_ids {
        if reference_ids.contains(id.as_str()) && !ordered.iter().any(|item| item == &id) {
            ordered.push(id);
        }
    }
    for reference in references {
        if !ordered.iter().any(|id| id == &reference.id) {
            ordered.push(reference.id.clone());
        }
    }
    if ordered.len() != references.len() {
        return Err(IngestError::Arguments(
            "el origen del split no cubre exactamente REFERENCE.csv".into(),
        ));
    }
    let labels: HashSet<&str> = references
        .iter()
        .filter(|record| record.class.as_str() == "A")
        .map(|record| record.id.as_str())
        .collect();
    let (train_count, valid_count) = group_counts(ordered.len())?;
    let mut rng = SimpleRng::new(seed);
    for _ in 0..256 {
        let mut shuffled = ordered.clone();
        rng.shuffle(&mut shuffled);
        let test_start = train_count + valid_count;
        let partitions = RecordPartitions {
            train: shuffled[..train_count].iter().cloned().collect(),
            valid: shuffled[train_count..test_start].iter().cloned().collect(),
            test: shuffled[test_start..].iter().cloned().collect(),
        };
        if each_has_both_classes(&partitions, &labels) {
            return Ok(partitions);
        }
    }
    Err(IngestError::Arguments(
        "no se pudo reproducir el split estratificado".into(),
    ))
}

fn csv_ids(path: &Path) -> Result<Vec<String>, IngestError> {
    let text = fs::read_to_string(path).map_err(|source| io_error(path, source))?;
    Ok(text
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(',').map(|(id, _)| id.trim().to_owned()))
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>())
}

fn group_counts(total: usize) -> Result<(usize, usize), IngestError> {
    let train = (total * 60 / 100).max(1);
    let valid = (total * 20 / 100).max(1);
    let test = total.saturating_sub(train + valid);
    if train == 0 || valid == 0 || test == 0 {
        return Err(IngestError::Arguments(
            "el split requiere tres conjuntos no vacíos".into(),
        ));
    }
    Ok((train, valid))
}

fn each_has_both_classes(partitions: &RecordPartitions, positives: &HashSet<&str>) -> bool {
    [&partitions.train, &partitions.valid, &partitions.test]
        .iter()
        .all(|partition| {
            let positive = partition.iter().any(|id| positives.contains(id.as_str()));
            positive && partition.iter().any(|id| !positives.contains(id.as_str()))
        })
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::{RecordClass, ReferenceRecord};

    fn references() -> Vec<ReferenceRecord> {
        (0..10)
            .map(|index| ReferenceRecord {
                id: format!("A{index:05}"),
                class: if index % 2 == 0 {
                    RecordClass::Atrial
                } else {
                    RecordClass::Normal
                },
            })
            .collect()
    }

    #[test]
    fn same_seed_repeats_the_partition() {
        let refs = references();
        let dir = std::env::temp_dir().join(format!("vitalgraph-partition-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("directorio");
        fs::write(
            dir.join("features.csv"),
            "group_id,label\nA00000,1\nA00001,0\nA00002,1\nA00003,0\nA00004,1\nA00005,0\nA00006,1\nA00007,0\nA00008,1\nA00009,0\n",
        )
        .expect("features");
        fs::write(
            dir.join("classes.csv"),
            "group_id,class\nA00000,A\nA00001,N\nA00002,A\nA00003,N\nA00004,A\nA00005,N\nA00006,A\nA00007,N\nA00008,A\nA00009,N\n",
        )
        .expect("classes");
        let first = split_records(&refs, &dir, 42).expect("split");
        let second = split_records(&refs, &dir, 42).expect("split");
        assert_eq!(first, second);
        let _ = fs::remove_dir_all(dir);
    }
}
