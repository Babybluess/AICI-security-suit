//! Ballast's Solana security rules.
//!
//! Each rule lives in its own module under `rules/` and implements
//! [`ballast_core::Rule`]. Add a new rule by creating a module, registering it
//! in [`all_rules`], adding cases to `benchmark/corpus`, and documenting it in
//! `docs/rules.md`.

use ballast_core::{Finding, ProgramModel, Rule};

mod names;
pub mod rules;

/// Every rule, in the order they are reported.
pub fn all_rules() -> Vec<Box<dyn Rule>> {
    use rules::*;
    vec![
        Box::new(MissingSigner),
        Box::new(MissingOwnerCheck),
        Box::new(ArbitraryCpi),
        Box::new(NonCanonicalBump),
        Box::new(DuplicateMutableAccounts),
        Box::new(InitIfNeeded),
        Box::new(UncheckedRemainingAccounts),
        Box::new(SysvarSpoofing),
    ]
}

/// Run every rule on the model. Findings are sorted by file, line, then rule.
pub fn run_all(model: &ProgramModel) -> Vec<Finding> {
    let mut out: Vec<Finding> = all_rules().iter().flat_map(|r| r.check(model)).collect();
    out.sort_by(|a, b| {
        (&a.location.file, a.location.line, a.rule_id).cmp(&(
            &b.location.file,
            b.location.line,
            b.rule_id,
        ))
    });
    out
}

#[cfg(test)]
mod tests;
