//! `ballast bench`: score the rules against a labelled corpus.
//!
//! - [`corpus`] reads cases and their `ballast-expect:` labels and scans them.
//! - [`score`] compares findings with labels (it never reads rule code).
//! - [`report`] renders the scores as a table or as JSON.
//!
//! The label format and metrics are documented in `benchmark/README.md`.

mod corpus;
mod report;
mod score;

pub use score::Gate;

use anyhow::{Context, Result};
use clap::ValueEnum;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum BenchFormat {
    Text,
    Json,
}

pub struct Options {
    pub corpus: PathBuf,
    pub format: BenchFormat,
    /// Write the report here instead of stdout.
    pub output: Option<PathBuf>,
    pub gate: Gate,
    /// Text format only: list every mismatch. JSON always includes them.
    pub verbose: bool,
}

/// Exit code 0 when every threshold is met, 1 when one is not. Errors (an
/// unreadable corpus, a malformed label) are returned and exit with 2.
pub fn run(opts: &Options) -> Result<ExitCode> {
    let cases = corpus::load(&opts.corpus)?;
    let rule_metas: Vec<_> = ballast_rules::all_rules()
        .iter()
        .map(|r| r.meta())
        .collect();
    let implemented: Vec<&str> = rule_metas.iter().map(|m| m.id).collect();
    let scores = score::score(&cases, &implemented);
    let failures = opts.gate.failures(&scores.gated);

    let rendered = match opts.format {
        BenchFormat::Text => report::text(&scores, opts.verbose),
        BenchFormat::Json => {
            let corpus = opts.corpus.to_string_lossy();
            serde_json::to_string_pretty(&report::json(&scores, &corpus, &failures))? + "\n"
        }
    };
    write_report(opts.output.as_deref(), &rendered)?;

    for failure in &failures {
        eprintln!("bench gate failed: {failure}");
    }
    Ok(if failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn write_report(output: Option<&Path>, report: &str) -> Result<()> {
    match output {
        Some(path) => {
            if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(dir)
                    .with_context(|| format!("creating {}", dir.display()))?;
            }
            std::fs::write(path, report).with_context(|| format!("writing {}", path.display()))
        }
        None => Ok(std::io::stdout().write_all(report.as_bytes())?),
    }
}

/// Clap value parser for thresholds: a number from 0 to 1.
pub fn parse_ratio(s: &str) -> Result<f64, String> {
    let value: f64 = s.parse().map_err(|_| format!("`{s}` is not a number"))?;
    if (0.0..=1.0).contains(&value) {
        Ok(value)
    } else {
        Err(format!("{value} is not between 0 and 1"))
    }
}
