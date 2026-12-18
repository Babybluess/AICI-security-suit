use ballast_core::{BodyFactKind, Finding, ProgramModel, Rule, RuleMeta, Severity};

/// SOL-PDA-005: `Pubkey::create_program_address` accepts any bump, so a user
/// supplied bump can derive a different, attacker-chosen PDA.
pub struct NonCanonicalBump;

impl Rule for NonCanonicalBump {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            id: "SOL-PDA-005",
            title: "PDA derived with a possibly non-canonical bump",
            severity: Severity::High,
            description:
                "`create_program_address` is called; unless the bump is the canonical one \
                          from `find_program_address` (or Anchor `bump`), several PDAs are valid.",
        }
    }

    fn check(&self, model: &ProgramModel) -> Vec<Finding> {
        model
            .body_facts
            .iter()
            .filter(|f| f.kind == BodyFactKind::CreateProgramAddress)
            .map(|f| {
                self.finding(
                    f.location.clone(),
                    "`create_program_address` is called; make sure the bump is canonical \
                     (prefer `find_program_address` or a stored canonical bump)"
                        .to_string(),
                )
            })
            .collect()
    }
}
