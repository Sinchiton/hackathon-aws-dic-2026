use std::{
    env, fs,
    path::{Path, PathBuf},
    process,
};

use vitalgraph_train::{
    generate_synthetic_csv, ClassDataset, CsvDataset, SyntheticConfig, TrainConfig, TrainError,
};

fn main() {
    if let Err(error) = run() {
        eprintln!("vitalgraph-train: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), TrainError> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("synthetic") => run_synthetic(&args[1..]),
        Some("train") => run_train(&args[1..]),
        Some(value) if value.starts_with('-') => run_train(&args),
        Some(value) => Err(TrainError::InvalidConfig(format!(
            "subcomando desconocido: {value}; use train o synthetic"
        ))),
        None => run_train(&args),
    }
}

fn run_train(args: &[String]) -> Result<(), TrainError> {
    let channel = value(args, "--channel")
        .or_else(|| env::var("SM_CHANNEL_TRAIN").ok())
        .or_else(|| env::var("VITALGRAPH_TRAIN_CHANNEL").ok())
        .unwrap_or_else(|| "/opt/ml/input/data/train".into());
    let output = value(args, "--output")
        .or_else(|| env::var("SM_MODEL_DIR").ok())
        .or_else(|| env::var("VITALGRAPH_MODEL_DIR").ok())
        .unwrap_or_else(|| "/opt/ml/model".into());
    let input = match value(args, "--input") {
        Some(path) => PathBuf::from(path),
        None => find_csv(&PathBuf::from(&channel))?,
    };
    let classes_path = value(args, "--classes").map(PathBuf::from).or_else(|| {
        let candidate = input.with_file_name("classes.csv");
        candidate.is_file().then_some(candidate)
    });
    let mut dataset = CsvDataset::from_path(&input)?;
    if let Some(classes_path) = classes_path {
        dataset = dataset.with_classes(ClassDataset::from_path(&classes_path)?.records);
    }
    let explicit_provenance =
        value(args, "--data-provenance").or_else(|| env::var("VITALGRAPH_DATA_PROVENANCE").ok());
    let provenance = explicit_provenance.clone().or_else(|| {
        let marker = provenance_path(&input);
        fs::read_to_string(marker)
            .ok()
            .map(|value| value.trim().to_owned())
    });
    if let Some(provenance) = provenance
        .filter(|value| !value.is_empty())
        .filter(|value| *value != "challenge2017_public" || explicit_provenance.is_some())
    {
        dataset.data_provenance = provenance;
    }
    if let Some(order) = value(args, "--feature-order") {
        let expected = order
            .split(',')
            .map(str::trim)
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if expected != dataset.feature_order {
            return Err(TrainError::InvalidDataset(
                "--feature-order no coincide con el CSV".into(),
            ));
        }
    }
    let mut config = TrainConfig::default();
    if let Some(target) = value(args, "--target") {
        config.target = target;
    }
    config.seed = parse_value(args, "--seed", config.seed)?;
    config.epochs = parse_value(args, "--epochs", config.epochs)?;
    config.learning_rate = parse_value(args, "--learning-rate", config.learning_rate)?;
    config.l2 = parse_value(args, "--l2", config.l2)?;
    config.abstention_margin = value(args, "--abstention-margin")
        .map(|raw| raw.parse::<f64>())
        .transpose()
        .map_err(|_| TrainError::InvalidConfig("--abstention-margin inválido".into()))?;
    let model = vitalgraph_train::train(&dataset, &config)?;
    model.write_outputs(&PathBuf::from(&output))?;
    println!("modelo y métricas escritos en {}", output);
    Ok(())
}

fn run_synthetic(args: &[String]) -> Result<(), TrainError> {
    let mut config = SyntheticConfig::default();
    config.groups = parse_value(args, "--groups", config.groups)?;
    config.rows_per_group = parse_value(args, "--rows-per-group", config.rows_per_group)?;
    config.seed = parse_value(args, "--seed", config.seed)?;
    if let Some(order) = value(args, "--feature-order") {
        config.feature_order = order.split(',').map(str::trim).map(str::to_owned).collect();
    }
    let output = PathBuf::from(value(args, "--output").unwrap_or_else(|| "synthetic.csv".into()));
    if let Some(parent) = output.parent().filter(|path| !path.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output, generate_synthetic_csv(&config)?)?;
    fs::write(provenance_path(&output), "synthetic_fixture_only\n")?;
    println!("dataset sintético escrito en {}", output.display());
    Ok(())
}

fn provenance_path(input: &Path) -> PathBuf {
    PathBuf::from(format!("{}.provenance", input.display()))
}

fn find_csv(channel: &PathBuf) -> Result<PathBuf, TrainError> {
    if channel.is_file() {
        return Ok(channel.clone());
    }
    let mut files = fs::read_dir(channel)
        .map_err(|_| TrainError::MissingInput(channel.display().to_string()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "csv"))
        .collect::<Vec<_>>();
    files.sort();
    files
        .into_iter()
        .next()
        .ok_or_else(|| TrainError::MissingInput(channel.display().to_string()))
}

fn value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == flag)
        .map(|pair| pair[1].clone())
}

fn parse_value<T: std::str::FromStr>(
    args: &[String],
    flag: &str,
    default: T,
) -> Result<T, TrainError> {
    value(args, flag)
        .map(|raw| raw.parse::<T>())
        .transpose()
        .map_err(|_| TrainError::InvalidConfig(format!("{flag} inválido")))
        .map(|parsed| parsed.unwrap_or(default))
}
