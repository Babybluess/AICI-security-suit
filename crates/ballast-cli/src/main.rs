//! `ballast`: scan Solana programs for security issues.

mod bench;

use anyhow::{bail, Context, Result};
use ballast_core::{Finding, Severity};
use bench::BenchFormat;
use clap::{Parser, Subcommand, ValueEnum};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "ballast",
    version,
    about = "Security analyzer for Solana programs"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Scan a program directory or file.
    Scan {
        /// Directory or .rs file to scan.
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
        /// Write the report to this file instead of stdout.
        #[arg(long, short)]
        output: Option<PathBuf>,
        /// Exit with code 1 when a finding is at or above this severity
        /// (low, medium, high, critical). Off by default.
        #[arg(long)]
        fail_on: Option<String>,
        /// Base directory for paths in SARIF output (default: current dir).
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// List all rules.
    Rules,
    /// Score the rules against a labelled corpus (see benchmark/README.md).
    Bench {
        #[arg(default_value = "benchmark/corpus")]
        corpus: PathBuf,
        #[arg(long, value_enum, default_value_t = BenchFormat::Text)]
        format: BenchFormat,
        /// Write the report to this file instead of stdout.
        #[arg(long, short)]
        output: Option<PathBuf>,
        /// Fail if precision outside known-gaps/ is below this (0–1).
        #[arg(long, value_parser = bench::parse_ratio)]
        min_precision: Option<f64>,
        /// Fail if recall outside known-gaps/ is below this (0–1).
        #[arg(long, value_parser = bench::parse_ratio)]
        min_recall: Option<f64>,
        /// Text format: also print every mismatch.
        #[arg(long, short)]
        verbose: bool,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
    Sarif,
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode> {
    match Cli::parse().cmd {
        Cmd::Scan {
            path,
            format,
            output,
            fail_on,
            root,
        } => scan(path, format, output, fail_on, root),
        Cmd::Rules => {
            for r in ballast_rules::all_rules() {
                let m = r.meta();
                println!("{:<13} {:<9} {}", m.id, m.severity, m.title);
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Bench {
            corpus,
            format,
            output,
            min_precision,
            min_recall,
            verbose,
        } => bench::run(&bench::Options {
            corpus,
            format,
            output,
            gate: bench::Gate {
                min_precision,
                min_recall,
            },
            verbose,
        }),
    }
}

fn scan(
    path: PathBuf,
    format: Format,
    output: Option<PathBuf>,
    fail_on: Option<String>,
    root: Option<PathBuf>,
) -> Result<ExitCode> {
    let threshold = match fail_on.as_deref() {
        None => None,
        Some(s) => match Severity::parse(s) {
            Some(t) => Some(t),
            None => bail!("--fail-on must be one of low, medium, high, critical (got `{s}`)"),
        },
    };
    if !path.exists() {
        bail!("{} does not exist", path.display());
    }
    let model = ballast_parser::parse_path(&path)?;
    let findings = ballast_rules::run_all(&model);

    let report = match format {
        Format::Text => text_report(&findings, model.files.len()),
        Format::Json => serde_json::to_string_pretty(&findings)? + "\n",
        Format::Sarif => {
            let root = match root {
                Some(r) => r,
                None => std::env::current_dir()?,
            };
            let root = root.canonicalize().unwrap_or(root);
            let abs: Vec<Finding> = findings
                .iter()
                .cloned()
                .map(|mut f| {
                    f.location.file = f.location.file.canonicalize().unwrap_or(f.location.file);
                    f
                })
                .collect();
            let metas: Vec<_> = ballast_rules::all_rules()
                .iter()
                .map(|r| r.meta())
                .collect();
            let sarif = ballast_sarif::to_sarif(&abs, &metas, &root, env!("CARGO_PKG_VERSION"));
            serde_json::to_string_pretty(&sarif)? + "\n"
        }
    };

    match output {
        Some(p) => {
            std::fs::write(&p, report).with_context(|| format!("writing {}", p.display()))?
        }
        None => std::io::stdout().write_all(report.as_bytes())?,
    }

    let failed = threshold.is_some_and(|t| findings.iter().any(|f| f.severity >= t));
    Ok(if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

fn text_report(findings: &[Finding], files: usize) -> String {
    let mut s = String::new();
    for f in findings {
        s.push_str(&format!(
            "{}:{}:{}  {:<8} {}  {}\n    {}\n",
            f.location.file.display(),
            f.location.line,
            f.location.column,
            f.severity,
            f.rule_id,
            f.title,
            f.message
        ));
    }
    let count = |sev| findings.iter().filter(|f| f.severity == sev).count();
    s.push_str(&format!(
        "\n{} findings in {} files (critical {}, high {}, medium {}, low {})\n",
        findings.len(),
        files,
        count(Severity::Critical),
        count(Severity::High),
        count(Severity::Medium),
        count(Severity::Low)
    ));
    s
}
