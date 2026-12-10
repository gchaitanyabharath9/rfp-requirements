#![forbid(unsafe_code)]

use rfp_shall_extractor::{
    extract_ext, to_csv_with_ids, to_json, to_markdown, ExtraOptions, Options,
};
use std::io::{Read, Write};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: rfp-shall-extractor <file|-> [options]

Extract obligation sentences (shall, must, is/are required to, and
\"the <subject> will\") from a UTF-8 plain-text or Markdown file.
Use '-' to read standard input.

Options:
  --format json|csv|markdown  Output format (default: json; 'md' = markdown)
  --will-subjects a,b,c       Subjects for which \"the <subject> will\" counts
                              (default: contractor,offeror,vendor)
  --advisory                  Also report should (Recommendation), may
                              (Permission) and may not (Prohibition)
  --context N                 Attach N lines before and after (JSON only)
  --dedup                     Report identical sentences once, with every
                              other location in also_at
  -h, --help                  Show this help
  -V, --version               Show version";

enum Format {
    Json,
    Csv,
    Markdown,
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
    let mut extra = ExtraOptions::default();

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
                    Some("markdown" | "md") => Format::Markdown,
                    Some(other) => {
                        return Err(format!(
                            "unknown format '{other}' (use json, csv or markdown)"
                        ))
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
            "--advisory" => extra.advisory = true,
            "--dedup" => extra.dedup = true,
            "--context" => {
                let v = args.next().ok_or("--context needs a value")?;
                extra.context_lines = v
                    .parse::<usize>()
                    .ok()
                    .filter(|n| *n <= 1000)
                    .ok_or_else(|| format!("--context needs a number from 0 to 1000, got '{v}'"))?;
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
    if extra.context_lines > 0 && !matches!(format, Format::Json) {
        return Err("--context is only supported with --format json".into());
    }
    let input = if path == "-" {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("reading stdin: {e}"))?;
        buf
    } else {
        std::fs::read_to_string(&path).map_err(|e| format!("reading '{path}': {e}"))?
    };

    let found = extract_ext(&input, &opts, &extra);
    let rendered = match format {
        Format::Json => to_json(&found) + "\n",
        Format::Csv => to_csv_with_ids(&found, extra.dedup),
        Format::Markdown => to_markdown(&found),
    };
    std::io::stdout()
        .write_all(rendered.as_bytes())
        .map_err(|e| format!("writing output: {e}"))
}
