use std::env;
use std::fs;
use std::process::ExitCode;

use nonce_tracker::{analyze, parse_json_line};

struct Args {
    path: String,
    address: String,
    start: u64,
}

fn usage() -> &'static str {
    "usage: nonces <txs.jsonl> --address <0x...> [--start <nonce>]"
}

fn parse_args() -> Result<Args, String> {
    let mut path = None;
    let mut address = None;
    let mut start = 0u64;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--address" => {
                address = Some(args.next().ok_or("missing value for --address")?);
            }
            "--start" => {
                let raw = args.next().ok_or("missing value for --start")?;
                start = raw
                    .parse()
                    .map_err(|_| format!("invalid start nonce: {raw}"))?;
            }
            "-h" | "--help" => return Err(usage().to_string()),
            other if other.starts_with('-') => {
                return Err(format!("unknown flag: {other}"));
            }
            other => {
                if path.is_some() {
                    return Err(format!("unexpected argument: {other}"));
                }
                path = Some(other.to_string());
            }
        }
    }

    Ok(Args {
        path: path.ok_or_else(|| usage().to_string())?,
        address: address.ok_or_else(|| usage().to_string())?,
        start,
    })
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    let text = match fs::read_to_string(&args.path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("read {}: {error}", args.path);
            return ExitCode::from(2);
        }
    };

    let mut records = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match parse_json_line(line) {
            Ok(record) => records.push(record),
            Err(error) => {
                eprintln!("line {}: {error}", index + 1);
                return ExitCode::from(2);
            }
        }
    }

    let report = analyze(&records, &args.address, args.start);
    println!("{}", report.summary_line());
    for gap in &report.gaps {
        println!("gap {}..{}", gap.start, gap.end);
    }
    for (nonce, count) in &report.duplicates {
        println!("duplicate nonce {} x{}", nonce, count);
    }

    if report.has_findings() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
