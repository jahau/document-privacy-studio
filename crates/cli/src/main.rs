//! `document-privacy-inspect`: inspect a document from the command line.
//!
//! The input is opened read-only. A report is written to standard output or,
//! with `--output`, to a new file (never to the input file, and an existing
//! file only with `--force`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use document_privacy_core::report::ReportStatus;
use document_privacy_core::{Limits, inspect_path, render};

const USAGE: &str = "\
Usage: document-privacy-inspect [--format markdown|json|html] [--output FILE [--force]] DOCUMENT

Inspects DOCX, XLSX, PPTX and ODT files for privacy-relevant metadata, read-only.

Options:
  --format FORMAT   Report format: markdown (default), json or html
  --output FILE     Write the report to FILE instead of standard output
  --force           Allow --output to replace an existing file
  --help            Show this help
  --version         Show the version

Exit status: 0 inspected (complete or partial), 2 usage or output error,
3 unsupported format, 4 the file could not be inspected.";

#[derive(Clone, Copy)]
enum OutputFormat {
    Markdown,
    Json,
    Html,
}

struct Args {
    format: OutputFormat,
    output: Option<PathBuf>,
    force: bool,
    input: PathBuf,
}

fn parse_args() -> Result<Option<Args>, String> {
    let mut format = OutputFormat::Markdown;
    let mut output = None;
    let mut force = false;
    let mut input = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!("{USAGE}");
                return Ok(None);
            }
            Some("--version" | "-V") => {
                println!("document-privacy-inspect {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            Some("--format") => {
                format = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("markdown" | "md") => OutputFormat::Markdown,
                    Some("json") => OutputFormat::Json,
                    Some("html") => OutputFormat::Html,
                    _ => return Err("--format needs markdown, json or html".into()),
                };
            }
            Some("--output" | "-o") => {
                output = Some(PathBuf::from(
                    args.next().ok_or("--output needs a file name")?,
                ));
            }
            Some("--force") => force = true,
            Some(s) if s.starts_with('-') && s.len() > 1 => {
                return Err(format!("unknown option {s}"));
            }
            _ => {
                if input.replace(PathBuf::from(&arg)).is_some() {
                    return Err("only one document can be inspected at a time".into());
                }
            }
        }
    }
    let input = input.ok_or("no document given")?;
    if force && output.is_none() {
        return Err("--force only applies to --output".into());
    }
    Ok(Some(Args {
        format,
        output,
        force,
        input,
    }))
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(Some(a)) => a,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let report = inspect_path(&args.input, &Limits::default());
    let text = match args.format {
        OutputFormat::Markdown => render::to_markdown(&report),
        OutputFormat::Json => render::to_json(&report),
        OutputFormat::Html => render::to_html(&report),
    };
    match &args.output {
        None => print!("{text}"),
        Some(out) => {
            if same_file(out, &args.input) {
                eprintln!("error: the report would overwrite the inspected document");
                return ExitCode::from(2);
            }
            let result = if args.force {
                std::fs::write(out, &text)
            } else {
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(out)
                    .and_then(|mut f| std::io::Write::write_all(&mut f, text.as_bytes()))
            };
            if let Err(e) = result {
                eprintln!("error: cannot write {}: {e}", out.display());
                return ExitCode::from(2);
            }
        }
    }
    match report.status {
        ReportStatus::Complete | ReportStatus::Partial => ExitCode::SUCCESS,
        ReportStatus::Unsupported => ExitCode::from(3),
        ReportStatus::Failed => ExitCode::from(4),
    }
}
