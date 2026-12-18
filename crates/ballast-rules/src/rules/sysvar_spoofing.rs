use crate::names::is_sysvar_like;
use ballast_core::{Finding, ProgramModel, Rule, RuleMeta, Severity};

/// SOL-SYS-012: a sysvar read through a raw account with no address check. The
/// Wormhole exploit (2022) passed a fake instructions sysvar this way.
pub struct SysvarSpoofing;

impl Rule for SysvarSpoofing {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            id: "SOL-SYS-012",
            title: "Sysvar account is not address-checked",
            severity: Severity::High,
            description: "A sysvar is passed as AccountInfo/UncheckedAccount without \
                          `address = sysvar::...::ID`. Use `Sysvar<'info, T>` or pin the address.",
        }
    }

    fn check(&self, model: &ProgramModel) -> Vec<Finding> {
        model
            .accounts_structs
            .iter()
            .flat_map(|s| s.fields.iter().map(move |f| (s, f)))
            .filter(|(_, f)| {
                f.ty.is_unchecked()
                    && is_sysvar_like(&f.name)
                    && f.attrs.address.is_none()
                    && f.attrs.constraints.is_empty()
            })
            .map(|(s, f)| {
                self.finding(
                    f.location.clone(),
                    format!(
                        "`{}.{}` looks like a sysvar but its address is not checked; \
                         use `Sysvar<'info, T>` or `#[account(address = ...)]`",
                        s.name, f.name
                    ),
                )
            })
            .collect()
    }
}
