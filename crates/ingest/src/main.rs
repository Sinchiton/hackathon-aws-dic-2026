use std::{env, path::PathBuf, process::ExitCode};

use vitalgraph_ingest::{extract, ExtractOptions, IngestError};

fn main() -> ExitCode {
    match run() {
        Ok(summary) => {
            println!(
                "procesados: {}, analizados: {}, abstenciones: {}",
                summary.totals.read, summary.totals.analyzed, summary.totals.abstained
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<vitalgraph_ingest::Summary, IngestError> {
    let mut args = env::args().skip(1);
    if args.next().as_deref() != Some("extract") {
        return Err(IngestError::Arguments(
            "uso: vitalgraph-ingest extract --dir <ruta> --out <carpeta> [--limit N]".into(),
        ));
    }
    let mut dir = None;
    let mut out = None;
    let mut limit = None;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--dir" => dir = Some(next_path(&mut args, "--dir")?),
            "--out" => out = Some(next_path(&mut args, "--out")?),
            "--limit" => {
                let value = args
                    .next()
                    .ok_or_else(|| IngestError::Arguments("--limit requiere un entero".into()))?;
                limit = Some(value.parse::<usize>().map_err(|_| {
                    IngestError::Arguments("--limit requiere un entero no negativo".into())
                })?);
            }
            _ => {
                return Err(IngestError::Arguments(format!(
                    "opción desconocida: {argument}"
                )))
            }
        }
    }
    let dir = dir
        .or_else(|| env::var_os("CHALLENGE2017_DIR").map(PathBuf::from))
        .ok_or_else(|| IngestError::Arguments("falta --dir o CHALLENGE2017_DIR".into()))?;
    let out = out.ok_or_else(|| IngestError::Arguments("falta --out".into()))?;
    extract(&ExtractOptions { dir, out, limit })
}

fn next_path<I>(args: &mut I, flag: &str) -> Result<PathBuf, IngestError>
where
    I: Iterator<Item = String>,
{
    args.next()
        .map(PathBuf::from)
        .ok_or_else(|| IngestError::Arguments(format!("{flag} requiere una ruta")))
}
