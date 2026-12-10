#![forbid(unsafe_code)]

use rfp_shall_extractor::{extract_with, to_csv, to_json, Options};
use std::io::{Read, Write};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: rfp-shall-extractor <file|-> [--format json|csv] [--will-subjects a,b,c]

Extract obligation sentences (shall, must, is/are required to, and
\"the <subject> will\") from a UTF-8 plain-text or Markdown file.
Use '-' to read standard input.

Options:
  --format json|csv        Output format (default: json)
  --will-subjects a,b,c    Subjects for which \"the <subject> will\" counts
                           (default: contractor,offeror,vendor)
  -h, --help               Show this help
  -V, --version            Show version";

enum Format {
    Json,
    Csv,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut path: Option<String> = None;
    let mut format = Format::Json;
    let mut opts = Options::default();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            "-V" | "--version" => {
                println!("rfp-shall-extractor {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--format" => {
                format = match args.next().as_deref() {
                    Some("json") => Format::Json,
                    Some("csv") => Format::Csv,
                    Some(other) => {
                        return Err(format!("unknown format '{other}' (use json or csv)"))
                    }
                    None => return Err("--format needs a value".into()),
                }
            }
            "--will-subjects" => {
                let v = args.next().ok_or("--will-subjects needs a value")?;
                opts.will_subjects = v
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
            s if s.starts_with("--") => return Err(format!("unknown option '{s}'\n\n{USAGE}")),
            _ => {
                if path.is_some() {
                    return Err(format!("only one input file is accepted\n\n{USAGE}"));
                }
                path = Some(arg);
            }
        }
    }

    let path = path.ok_or_else(|| format!("missing input file\n\n{USAGE}"))?;
    let input = if path == "-" {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("reading stdin: {e}"))?;
        buf
    } else {
        std::fs::read_to_string(&path).map_err(|e| format!("reading '{path}': {e}"))?
    };

    let found = extract_with(&input, &opts);
    let rendered = match format {
        Format::Json => to_json(&found) + "\n",
        Format::Csv => to_csv(&found),
    };
    std::io::stdout()
        .write_all(rendered.as_bytes())
        .map_err(|e| format!("writing output: {e}"))
}
