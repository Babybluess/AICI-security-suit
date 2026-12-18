use crate::names::is_program_like;
use ballast_core::{Finding, ProgramModel, Rule, RuleMeta, Severity};

/// SOL-CPI-004: a program account passed as a raw account with no `address`
/// constraint. A CPI into it can be redirected to an attacker's program.
pub struct ArbitraryCpi;

impl Rule for ArbitraryCpi {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            id: "SOL-CPI-004",
            title: "CPI target program is not pinned",
            severity: Severity::Critical,
            description:
                "A program account is AccountInfo/UncheckedAccount without `address = ...`. \
                          Use `Program<'info, T>` or pin the program id.",
        }
    }

    fn check(&self, model: &ProgramModel) -> Vec<Finding> {
        model
            .accounts_structs
            .iter()
            .flat_map(|s| s.fields.iter().map(move |f| (s, f)))
            .filter(|(_, f)| {
                f.ty.is_unchecked()
                    && is_program_like(&f.name)
                    && f.attrs.address.is_none()
                    && f.attrs.constraints.is_empty()
            })
            .map(|(s, f)| {
                self.finding(
                    f.location.clone(),
                    format!(
                        "`{}.{}` is used as a program but its id is never checked; \
                         use `Program<'info, T>` or `#[account(address = ...)]`",
                        s.name, f.name
                    ),
                )
            })
            .collect()
    }
}
