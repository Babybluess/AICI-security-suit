//! Scoring: compare findings with labels. This module never looks at rule
//! code, only at `(case, line, rule)` triples, so any tool's output could be
//! scored the same way.
//!
//! Two granularities are used, as in the OWASP Benchmark:
//!
//! - **Findings** (exact line match): TP, FP and FN, giving precision and
//!   recall (= true-positive rate).
//! - **Opportunities**: one per `(case, implemented rule)` pair where the case
//!   has no label for that rule. The rule should stay silent there. If it
//!   does, that is a true negative; if it fires, the opportunity is a false
//!   alarm. This gives the false-positive rate, and Youden's index = TPR − FPR.

use super::corpus::{Case, Hit};
use std::collections::{BTreeMap, BTreeSet};

/// Folder whose cases are expected misses: reported, never gated.
pub const KNOWN_GAPS: &str = "known-gaps";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub tp: usize,
    pub fp: usize,
    pub fn_: usize,
    /// Opportunities where the rule should stay silent.
    pub negatives: usize,
    /// Of those, the ones where it did.
    pub true_negatives: usize,
}

impl Counts {
    fn add(&mut self, other: &Counts) {
        self.tp += other.tp;
        self.fp += other.fp;
        self.fn_ += other.fn_;
        self.negatives += other.negatives;
        self.true_negatives += other.true_negatives;
    }

    /// TP / (TP + FP); 1.0 when nothing was reported.
    pub fn precision(&self) -> f64 {
        ratio(self.tp, self.tp + self.fp, 1.0)
    }

    /// TP / (TP + FN), the true-positive rate; 1.0 when nothing was expected.
    pub fn recall(&self) -> f64 {
        ratio(self.tp, self.tp + self.fn_, 1.0)
    }

    /// Share of opportunities where the rule fired although it should not.
    pub fn false_positive_rate(&self) -> f64 {
        ratio(self.negatives - self.true_negatives, self.negatives, 0.0)
    }

    /// TPR − FPR, from −1 to 1. 0 is no better than guessing.
    pub fn youden(&self) -> f64 {
        self.recall() - self.false_positive_rate()
    }
}

fn ratio(num: usize, den: usize, if_empty: f64) -> f64 {
    if den == 0 {
        if_empty
    } else {
        num as f64 / den as f64
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MismatchKind {
    FalsePositive,
    FalseNegative,
}

/// A finding without a label, or a label without a finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mismatch {
    pub case: String,
    pub line: usize,
    pub rule: String,
    pub kind: MismatchKind,
}

#[derive(Debug, Default)]
pub struct Scores {
    pub cases: usize,
    pub expected: usize,
    /// Every case.
    pub total: Counts,
    /// Every case outside [`KNOWN_GAPS`]: what CI thresholds apply to.
    pub gated: Counts,
    pub per_rule: BTreeMap<String, Counts>,
    pub per_folder: BTreeMap<String, Counts>,
    /// Sorted by case, line, rule.
    pub mismatches: Vec<Mismatch>,
}

/// Score `cases`. `implemented` lists the rules the analyzer can report; only
/// they have negative opportunities (a planned rule cannot raise a false
/// alarm) and each gets a row even when no case mentions it.
pub fn score(cases: &[Case], implemented: &[&str]) -> Scores {
    let implemented: BTreeSet<&str> = implemented.iter().copied().collect();
    let mut s = Scores {
        cases: cases.len(),
        per_rule: implemented
            .iter()
            .map(|id| (id.to_string(), Counts::default()))
            .collect(),
        ..Scores::default()
    };

    for case in cases {
        s.expected += case.expected.len();
        let mut case_total = Counts::default();

        let rules: BTreeSet<&str> = implemented
            .iter()
            .copied()
            .chain(case.expected.iter().map(|(_, r)| r.as_str()))
            .chain(case.actual.iter().map(|(_, r)| r.as_str()))
            .collect();

        for rule in rules {
            let expected = hits_for(&case.expected, rule);
            let actual = hits_for(&case.actual, rule);
            let mut c = Counts {
                tp: expected.intersection(&actual).count(),
                ..Counts::default()
            };
            for &line in actual.difference(&expected) {
                c.fp += 1;
                s.mismatches
                    .push(mismatch(case, line, rule, MismatchKind::FalsePositive));
            }
            for &line in expected.difference(&actual) {
                c.fn_ += 1;
                s.mismatches
                    .push(mismatch(case, line, rule, MismatchKind::FalseNegative));
            }
            if implemented.contains(rule) && expected.is_empty() {
                c.negatives = 1;
                c.true_negatives = usize::from(actual.is_empty());
            }
            s.per_rule.entry(rule.to_string()).or_default().add(&c);
            case_total.add(&c);
        }

        s.per_folder
            .entry(case.folder.clone())
            .or_default()
            .add(&case_total);
        s.total.add(&case_total);
        if case.folder != KNOWN_GAPS {
            s.gated.add(&case_total);
        }
    }

    s.mismatches.sort();
    s
}

fn hits_for(hits: &BTreeSet<Hit>, rule: &str) -> BTreeSet<usize> {
    hits.iter()
        .filter(|(_, r)| r == rule)
        .map(|(line, _)| *line)
        .collect()
}

fn mismatch(case: &Case, line: usize, rule: &str, kind: MismatchKind) -> Mismatch {
    Mismatch {
        case: case.id.clone(),
        line,
        rule: rule.to_string(),
        kind,
    }
}

/// Minimum scores CI requires, checked against [`Scores::gated`].
#[derive(Debug, Default, Clone, Copy)]
pub struct Gate {
    pub min_precision: Option<f64>,
    pub min_recall: Option<f64>,
}

impl Gate {
    /// One message per threshold that is not met; empty when the gate passes.
    pub fn failures(&self, c: &Counts) -> Vec<String> {
        let checks = [
            ("precision", self.min_precision, c.precision()),
            ("recall", self.min_recall, c.recall()),
        ];
        checks
            .into_iter()
            .filter_map(|(name, min, value)| {
                min.filter(|m| value < *m)
                    .map(|m| format!("{name} {value:.2} is below the required {m:.2}"))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(id: &str, expected: &[(usize, &str)], actual: &[(usize, &str)]) -> Case {
        let set = |hits: &[(usize, &str)]| hits.iter().map(|(l, r)| (*l, r.to_string())).collect();
        Case {
            id: id.to_string(),
            folder: id.split('/').next().unwrap().to_string(),
            expected: set(expected),
            actual: set(actual),
        }
    }

    #[test]
    fn counts_findings_and_opportunities() {
        let cases = [
            // TP for A; B stays silent (TN).
            case("vulnerable/a.rs", &[(3, "A")], &[(3, "A")]),
            // A fires on the wrong line: one FP and one FN, no opportunity.
            case("vulnerable/b.rs", &[(5, "A")], &[(6, "A")]),
            // Clean: A fires (false alarm), B silent (TN).
            case("clean/c.rs", &[], &[(2, "A")]),
            // Planned rule P: an FN, but no opportunity since it is not implemented.
            case("known-gaps/d.rs", &[(9, "P")], &[]),
        ];
        let s = score(&cases, &["A", "B"]);

        let a = s.per_rule["A"];
        assert_eq!((a.tp, a.fp, a.fn_), (1, 2, 1));
        assert_eq!((a.negatives, a.true_negatives), (2, 1));
        assert_eq!(a.false_positive_rate(), 0.5);

        let b = s.per_rule["B"];
        assert_eq!((b.negatives, b.true_negatives), (4, 4));
        assert_eq!(b.youden(), 1.0);

        let p = s.per_rule["P"];
        assert_eq!((p.fn_, p.negatives), (1, 0));

        assert_eq!(s.total.fn_, 2);
        assert_eq!(s.gated.fn_, 1, "known gaps are not gated");
        assert_eq!(s.per_folder["clean"].fp, 1);
        assert_eq!(s.expected, 3);
        assert_eq!(s.mismatches.len(), 4);
        assert_eq!(s.mismatches[0].case, "clean/c.rs");
    }

    #[test]
    fn empty_counts_are_neutral() {
        let c = Counts::default();
        assert_eq!(
            (c.precision(), c.recall(), c.false_positive_rate()),
            (1.0, 1.0, 0.0)
        );
    }

    #[test]
    fn gate_reports_each_failed_threshold() {
        let c = Counts {
            tp: 1,
            fp: 1,
            fn_: 3,
            ..Counts::default()
        };
        let gate = Gate {
            min_precision: Some(0.5),
            min_recall: Some(0.5),
        };
        assert_eq!(
            gate.failures(&c),
            vec!["recall 0.25 is below the required 0.50"]
        );
        assert!(Gate::default().failures(&c).is_empty());
    }
}
