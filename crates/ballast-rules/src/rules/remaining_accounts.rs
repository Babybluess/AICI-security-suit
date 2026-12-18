use ballast_core::{BodyFactKind, Finding, ProgramModel, Rule, RuleMeta, Severity};

/// SOL-REM-009: `remaining_accounts` bypass every Anchor constraint, so each one
/// must be validated by hand (owner, key, signer, writability).
pub struct UncheckedRemainingAccounts;

impl Rule for UncheckedRemainingAccounts {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            id: "SOL-REM-009",
            title: "`remaining_accounts` are read",
            severity: Severity::Medium,
            description: "Accounts from `ctx.remaining_accounts` get no Anchor validation. \
                          Check owner, key and signer for each before use.",
        }
    }

    fn check(&self, model: &ProgramModel) -> Vec<Finding> {
        model
            .body_facts
            .iter()
            .filter(|f| f.kind == BodyFactKind::RemainingAccounts)
            .map(|f| {
                self.finding(
                    f.location.clone(),
                    "`remaining_accounts` skip Anchor's checks; validate owner, key and signer \
                     of each account before use"
                        .to_string(),
                )
            })
            .collect()
    }
}
