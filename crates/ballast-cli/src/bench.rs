//! `ballast bench`: precision and recall against a labelled corpus.
//!
//! A case is any `.rs` file under the corpus directory. Expected findings are
//! marked on the line where they should be reported:
//!
//! ```text
//! pub authority: AccountInfo<'info>, // ballast-expect: SOL-AUTH-001
//! ```
//!
//! Several ids can be listed, separated by commas. A file with no markers is a
//! clean case: every finding in it counts as a false positive.

use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const MARKER: &str = "ballast-expect:";

type Key = (PathBuf, usize, String);

#[derive(Default)]
struct Score {
    tp: usize,
    fp: usize,
    fn_: usize,
}

impl Score {
    fn precision(&self) -> f64 {
        ratio(self.tp, self.tp + self.fp)
    }
    fn recall(&self) -> f64 {
        ratio(self.tp, self.tp + self.fn_)
    }
}

fn ratio(a: usize, b: usize) -> f64 {
    if b == 0 {
        1.0
    } else {
        a as f64 / b as f64
    }
}

pub fn run(
    corpus: &Path,
    min_precision: Option<f64>,
    min_recall: Option<f64>,
    verbose: bool,
) -> Result<ExitCode> {
    let files = ballast_parser::rust_files(corpus);
    if files.is_empty() {
        anyhow::bail!("no .rs files under {}", corpus.display());
    }

    let mut expected: BTreeSet<Key> = BTreeSet::new();
    let mut actual: BTreeSet<Key> = BTreeSet::new();
    for file in &files {
        let src = std::fs::read_to_string(file)?;
        for (i, line) in src.lines().enumerate() {
            if let Some(pos) = line.find(MARKER) {
                for id in line[pos + MARKER.len()..].split(',') {
                    let id = id.trim();
                    if !id.is_empty() {
                        expected.insert((file.clone(), i + 1, id.to_string()));
                    }
                }
            }
        }
        let model = ballast_parser::parse_source(file, &src)?;
        for f in ballast_rules::run_all(&model) {
            actual.insert((file.clone(), f.location.line, f.rule_id.to_string()));
        }
    }

    let mut per_rule: BTreeMap<String, Score> = BTreeMap::new();
    for r in ballast_rules::all_rules() {
        per_rule.insert(r.meta().id.to_string(), Score::default());
    }
    let mut total = Score::default();
    for k in actual.union(&expected) {
        let s = per_rule.entry(k.2.clone()).or_default();
        match (actual.contains(k), expected.contains(k)) {
            (true, true) => {
                s.tp += 1;
                total.tp += 1;
            }
            (true, false) => {
                s.fp += 1;
                total.fp += 1;
                if verbose {
                    println!("FP  {}:{}  {}", k.0.display(), k.1, k.2);
                }
            }
            (false, true) => {
                s.fn_ += 1;
                total.fn_ += 1;
                if verbose {
                    println!("FN  {}:{}  {}", k.0.display(), k.1, k.2);
                }
            }
            (false, false) => unreachable!(),
        }
    }

    println!(
        "{:<13} {:>4} {:>4} {:>4} {:>10} {:>8}",
        "rule", "TP", "FP", "FN", "precision", "recall"
    );
    for (id, s) in &per_rule {
        println!(
            "{:<13} {:>4} {:>4} {:>4} {:>10.2} {:>8.2}",
            id,
            s.tp,
            s.fp,
            s.fn_,
            s.precision(),
            s.recall()
        );
    }
    println!(
        "{:<13} {:>4} {:>4} {:>4} {:>10.2} {:>8.2}",
        "TOTAL",
        total.tp,
        total.fp,
        total.fn_,
        total.precision(),
        total.recall()
    );
    println!(
        "{} cases, {} expected findings",
        files.len(),
        expected.len()
    );

    let mut ok = true;
    if let Some(p) = min_precision {
        if total.precision() < p {
            eprintln!(
                "precision {:.2} is below the required {p:.2}",
                total.precision()
            );
            ok = false;
        }
    }
    if let Some(r) = min_recall {
        if total.recall() < r {
            eprintln!("recall {:.2} is below the required {r:.2}", total.recall());
            ok = false;
        }
    }
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
