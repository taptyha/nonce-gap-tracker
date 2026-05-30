use std::env;
use std::fs::File;
use std::io::{BufReader, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use nonce_gap_tracker::{load_transactions, report_for_address};

struct Options {
    path: PathBuf,
    address: String,
}

fn parse_args<I: Iterator<Item = String>>(mut args: I) -> Result<Options, String> {
    let mut path = None;
    let mut address = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--address" => {
                address = Some(args.next().ok_or("--address needs a value")?);
            }
            "-h" | "--help" => {
                return Err("usage: nonces <txs.jsonl> --address 0xabc".to_string());
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown option {}", other));
            }
            other => {
                if path.is_some() {
                    return Err("only one input file is supported".to_string());
                }
                path = Some(PathBuf::from(other));
            }
        }
    }
    Ok(Options {
        path: path.ok_or("missing input file")?,
        address: address.ok_or("missing --address")?,
    })
}

fn run() -> Result<ExitCode, String> {
    let options = parse_args(env::args().skip(1))?;
    let file = File::open(&options.path)
        .map_err(|err| format!("cannot open {}: {}", options.path.display(), err))?;
    let records = load_transactions(BufReader::new(file)).map_err(|err| err.to_string())?;
    let report = report_for_address(&records, &options.address);
    let mut out = std::io::stdout().lock();
    writeln!(out, "address {}", report.address).map_err(|err| err.to_string())?;
    match (report.first, report.last) {
        (Some(first), Some(last)) => {
            writeln!(out, "range {}..={}", first, last).map_err(|err| err.to_string())?;
        }
        _ => {
            writeln!(out, "range empty").map_err(|err| err.to_string())?;
        }
    }
    writeln!(out, "observed {}", report.observed).map_err(|err| err.to_string())?;
    if report.duplicates.is_empty() {
        writeln!(out, "duplicates none").map_err(|err| err.to_string())?;
    } else {
        writeln!(out, "duplicates {}", join_numbers(&report.duplicates))
            .map_err(|err| err.to_string())?;
    }
    if report.missing.is_empty() {
        writeln!(out, "gaps none").map_err(|err| err.to_string())?;
    } else {
        writeln!(out, "gaps {}", join_numbers(&report.missing)).map_err(|err| err.to_string())?;
    }
    Ok(if report.is_clean() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn join_numbers(values: &[u64]) -> String {
    values
        .iter()
        .map(|number| number.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("nonces: {}", message);
            ExitCode::from(2)
        }
    }
}
