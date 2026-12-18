use crate::names::is_authority_like;
use ballast_core::{Finding, ProgramModel, Rule, RuleMeta, Severity};

/// SOL-AUTH-001: an account that looks like an authority is a raw
/// `AccountInfo`/`UncheckedAccount` with no `signer` constraint, so anyone can
/// pass any public key in its place.
pub struct MissingSigner;

impl Rule for MissingSigner {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            id: "SOL-AUTH-001",
            title: "Authority account is not required to sign",
            severity: Severity::Critical,
            description: "An authority-like account is declared as AccountInfo/UncheckedAccount \
                          without `signer`. Use `Signer<'info>` or add `#[account(signer)]`.",
        }
    }

    fn check(&self, model: &ProgramModel) -> Vec<Finding> {
        model
            .accounts_structs
            .iter()
            .flat_map(|s| s.fields.iter().map(move |f| (s, f)))
            .filter(|(_, f)| f.ty.is_unchecked() && is_authority_like(&f.name) && !f.attrs.signer)
            .map(|(s, f)| {
                self.finding(
                    f.location.clone(),
                    format!(
                        "`{}.{}` looks like an authority but is never checked as a signer; \
                         declare it as `Signer<'info>`",
                        s.name, f.name
                    ),
                )
            })
            .collect()
    }
}
