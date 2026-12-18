//! Rendering scores as a text table or as JSON.
//!
//! The JSON layout is versioned (`schema_version`) because results are stored
//! per commit and compared over time. Bump it on any breaking change.

use super::score::{Counts, MismatchKind, Scores, KNOWN_GAPS};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fmt::Write;

const SCHEMA_VERSION: u32 = 1;

pub fn text(s: &Scores, verbose: bool) -> String {
    let mut out = String::new();
    if verbose {
        for m in &s.mismatches {
            let kind = match m.kind {
                MismatchKind::FalsePositive => "FP",
                MismatchKind::FalseNegative => "FN",
            };
            let _ = writeln!(out, "{kind}  {}:{}  {}", m.case, m.line, m.rule);
        }
        if !s.mismatches.is_empty() {
            out.push('\n');
        }
    }

    table(&mut out, "rule", &s.per_rule);
    out.push('\n');
    table(&mut out, "folder", &s.per_folder);
    row(&mut out, "TOTAL", &s.total);
    row(&mut out, &format!("GATED (no {KNOWN_GAPS})"), &s.gated);
    let _ = writeln!(out, "\n{} cases, {} expected findings", s.cases, s.expected);
    out
}

fn table(out: &mut String, label: &str, rows: &BTreeMap<String, Counts>) {
    let _ = writeln!(
        out,
        "{label:<22} {:>4} {:>4} {:>4} {:>4} {:>10} {:>7} {:>6} {:>7}",
        "TP", "FP", "FN", "TN", "precision", "recall", "FPR", "youden"
    );
    for (name, c) in rows {
        row(out, name, c);
    }
}

fn row(out: &mut String, name: &str, c: &Counts) {
    let _ = writeln!(
        out,
        "{name:<22} {:>4} {:>4} {:>4} {:>4} {:>10.2} {:>7.2} {:>6.2} {:>7.2}",
        c.tp,
        c.fp,
        c.fn_,
        c.true_negatives,
        c.precision(),
        c.recall(),
        c.false_positive_rate(),
        c.youden()
    );
}

/// The full result as JSON. Paths are relative to the corpus and every
/// collection is sorted, so two runs on the same commit give identical output.
pub fn json(s: &Scores, corpus: &str, gate_failures: &[String]) -> Value {
    let mismatches: Vec<Value> = s
        .mismatches
        .iter()
        .map(|m| {
            json!({
                "kind": match m.kind {
                    MismatchKind::FalsePositive => "false_positive",
                    MismatchKind::FalseNegative => "false_negative",
                },
                "case": m.case,
                "line": m.line,
                "rule": m.rule,
            })
        })
        .collect();

    json!({
        "schema_version": SCHEMA_VERSION,
        "tool_version": env!("CARGO_PKG_VERSION"),
        "corpus": corpus,
        "cases": s.cases,
        "expected_findings": s.expected,
        "total": counts(&s.total),
        "gated": counts(&s.gated),
        "per_rule": by_name(&s.per_rule),
        "per_folder": by_name(&s.per_folder),
        "gate": {
            "passed": gate_failures.is_empty(),
            "failures": gate_failures,
        },
        "mismatches": mismatches,
    })
}

fn by_name(rows: &BTreeMap<String, Counts>) -> Value {
    let map: Map<String, Value> = rows.iter().map(|(k, c)| (k.clone(), counts(c))).collect();
    Value::Object(map)
}

fn counts(c: &Counts) -> Value {
    json!({
        "tp": c.tp,
        "fp": c.fp,
        "fn": c.fn_,
        "negatives": c.negatives,
        "true_negatives": c.true_negatives,
        "precision": round(c.precision()),
        "recall": round(c.recall()),
        "false_positive_rate": round(c.false_positive_rate()),
        "youden": round(c.youden()),
    })
}

/// Four decimals: enough to compare runs, short enough to diff by eye.
fn round(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}
