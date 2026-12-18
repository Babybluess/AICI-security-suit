use crate::names::{is_authority_like, is_program_like, is_sysvar_like};
use ballast_core::{Finding, ProgramModel, Rule, RuleMeta, Severity};

/// SOL-OWN-002: a raw account with no owner, address, seeds or custom
/// constraint. If the program reads its data, an attacker can pass a fake
/// account with arbitrary contents (the Cashio pattern).
pub struct MissingOwnerCheck;

impl Rule for MissingOwnerCheck {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            id: "SOL-OWN-002",
            title: "Unchecked account has no owner validation",
            severity: Severity::High,
            description: "AccountInfo/UncheckedAccount with no `owner`, `address`, `seeds` or \
                          `constraint`. Use a typed `Account<'info, T>` or add an owner check.",
        }
    }

    fn check(&self, model: &ProgramModel) -> Vec<Finding> {
        model
            .accounts_structs
            .iter()
            .flat_map(|s| s.fields.iter().map(move |f| (s, f)))
            .filter(|(_, f)| {
                let a = &f.attrs;
                f.ty.is_unchecked()
                    // Other rules own these roles.
                    && !is_authority_like(&f.name)
                    && !is_program_like(&f.name)
                    && !is_sysvar_like(&f.name)
                    && !a.signer
                    && a.owner.is_none()
                    && a.address.is_none()
                    && !a.seeds
                    && a.constraints.is_empty()
                    // Created in this instruction, so its owner is set here.
                    && !a.init
            })
            .map(|(s, f)| {
                let hint = if f.has_check_doc {
                    "its `/// CHECK:` comment is the only safeguard"
                } else {
                    "it has no `/// CHECK:` justification either"
                };
                self.finding(
                    f.location.clone(),
                    format!(
                        "`{}.{}` is unchecked and has no owner/address/seeds constraint; {hint}",
                        s.name, f.name
                    ),
                )
            })
            .collect()
    }
}
