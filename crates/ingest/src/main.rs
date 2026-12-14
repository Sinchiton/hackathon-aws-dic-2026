use std::{env, path::PathBuf, process::ExitCode};

use vitalgraph_ingest::{
    audit, catalog, extract, select_demo, AuditOptions, CatalogOptions, DemoOptions,
    ExtractOptions, IngestError,
};

fn main() -> ExitCode {
    match run() {
        Ok(Output::Summary(summary)) => {
            println!(
                "procesados: {}, analizados: {}, abstenciones: {}",
                summary.totals.read, summary.totals.analyzed, summary.totals.abstained
            );
            ExitCode::SUCCESS
        }
        Ok(Output::Demo(summary)) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&summary).expect("resumen serializable")
            );
            ExitCode::SUCCESS
        }
        Ok(Output::Catalog(summary)) => {
            println!(
                "catálogo escrito: {} ({} registros, {} bytes MAT)",
                summary.output.display(),
                summary.records,
                summary.total_mat_bytes
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

enum Output {
    Summary(vitalgraph_ingest::Summary),
    Demo(vitalgraph_ingest::DemoSummary),
    Catalog(vitalgraph_ingest::CatalogSummary),
}

fn run() -> Result<Output, IngestError> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("extract") => {
            let dir = required_path(&mut args, "--dir")?;
            let out = required_path(&mut args, "--out")?;
            let mut limit = None;
            while let Some(argument) = args.next() {
                if argument == "--limit" {
                    limit = Some(next_value(&mut args, "--limit")?.parse::<usize>().map_err(
                        |_| IngestError::Arguments("--limit requiere un entero no negativo".into()),
                    )?);
                } else {
                    return Err(IngestError::Arguments(format!(
                        "opción desconocida: {argument}"
                    )));
                }
            }
            Ok(Output::Summary(extract(&ExtractOptions {
                dir,
                out,
                limit,
            })?))
        }
        Some("audit") => {
            let dir = required_path(&mut args, "--dir")?;
            let out = required_path(&mut args, "--out")?;
            let split_source = required_path(&mut args, "--split-source")?;
            let seed = optional_seed(&mut args)?;
            Ok(Output::Summary(audit(&AuditOptions {
                dir,
                out,
                split_source,
                seed,
            })?))
        }
        Some("select-demo") => {
            let dir = required_path(&mut args, "--dir")?;
            let out = required_path(&mut args, "--out")?;
            let split_source = required_path(&mut args, "--split-source")?;
            let mut model = None;
            let mut seed = 42;
            while let Some(argument) = args.next() {
                match argument.as_str() {
                    "--model" => model = Some(PathBuf::from(next_value(&mut args, "--model")?)),
                    "--seed" => {
                        seed = next_value(&mut args, "--seed")?.parse().map_err(|_| {
                            IngestError::Arguments("--seed requiere un entero".into())
                        })?
                    }
                    _ => {
                        return Err(IngestError::Arguments(format!(
                            "opción desconocida: {argument}"
                        )))
                    }
                }
            }
            let model = model.unwrap_or_else(|| split_source.join("model").join("model.json"));
            Ok(Output::Demo(select_demo(&DemoOptions {
                dir,
                out,
                split_source,
                model,
                seed,
            })?))
        }
        Some("catalog") => {
            let dir = required_path(&mut args, "--dir")?;
            let mut out = PathBuf::from("data/catalog/public_records.json");
            let mut record_ids = Vec::new();
            while let Some(argument) = args.next() {
                match argument.as_str() {
                    "--out" => out = PathBuf::from(next_value(&mut args, "--out")?),
                    "--records" => record_ids.extend(
                        next_value(&mut args, "--records")?
                            .split(',')
                            .filter(|id| !id.trim().is_empty())
                            .map(|id| id.trim().to_owned()),
                    ),
                    value if value.starts_with("--") => {
                        return Err(IngestError::Arguments(format!(
                            "opción desconocida: {value}"
                        )))
                    }
                    value => record_ids.push(value.to_owned()),
                }
            }
            Ok(Output::Catalog(catalog(&CatalogOptions {
                dir,
                out,
                record_ids,
            })?))
        }
        Some(command) => Err(IngestError::Arguments(format!(
            "subcomando desconocido: {command}; use extract, audit, select-demo o catalog"
        ))),
        None => Err(IngestError::Arguments(
            "falta subcomando: use extract, audit, select-demo o catalog".into(),
        )),
    }
}

fn required_path<I>(args: &mut I, flag: &str) -> Result<PathBuf, IngestError>
where
    I: Iterator<Item = String>,
{
    let actual = args
        .next()
        .ok_or_else(|| IngestError::Arguments(format!("falta {flag}")))?;
    if actual != flag {
        return Err(IngestError::Arguments(format!("se esperaba {flag}")));
    }
    Ok(PathBuf::from(next_value(args, flag)?))
}

fn next_value<I>(args: &mut I, flag: &str) -> Result<String, IngestError>
where
    I: Iterator<Item = String>,
{
    args.next()
        .ok_or_else(|| IngestError::Arguments(format!("{flag} requiere un valor")))
}

fn optional_seed<I>(args: &mut I) -> Result<u64, IngestError>
where
    I: Iterator<Item = String>,
{
    let mut seed = 42;
    while let Some(argument) = args.next() {
        if argument == "--seed" {
            seed = next_value(args, "--seed")?
                .parse()
                .map_err(|_| IngestError::Arguments("--seed requiere un entero".into()))?;
        } else {
            return Err(IngestError::Arguments(format!(
                "opción desconocida: {argument}"
            )));
        }
    }
    Ok(seed)
}
