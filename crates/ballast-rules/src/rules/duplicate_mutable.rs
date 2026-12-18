use ballast_core::{Finding, ProgramModel, Rule, RuleMeta, Severity};

/// SOL-DUP-006: two mutable accounts of the same data type with nothing that
/// stops the caller from passing the same account twice (e.g. transfer to
/// yourself to double a balance).
pub struct DuplicateMutableAccounts;

impl Rule for DuplicateMutableAccounts {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            id: "SOL-DUP-006",
            title: "Two mutable accounts of the same type may alias",
            severity: Severity::High,
            description:
                "Two `mut` accounts share a data type and no constraint compares their keys. \
                          Add `constraint = a.key() != b.key()`.",
        }
    }

    fn check(&self, model: &ProgramModel) -> Vec<Finding> {
        let mut out = Vec::new();
        for s in &model.accounts_structs {
            let muts: Vec<_> = s
                .fields
                .iter()
                .filter(|f| f.attrs.mutable && !f.attrs.init && f.ty.data_type().is_some())
                .collect();
            for (i, a) in muts.iter().enumerate() {
                for b in &muts[i + 1..] {
                    if a.ty.data_type() != b.ty.data_type() {
                        continue;
                    }
                    let guarded = [a, b].iter().any(|f| {
                        f.attrs
                            .constraints
                            .iter()
                            .any(|c| c.contains(&a.name) && c.contains(&b.name) && c.contains("!="))
                    });
                    // Distinct PDAs cannot alias.
                    let both_pdas = a.attrs.seeds && b.attrs.seeds;
                    if !guarded && !both_pdas {
                        out.push(self.finding(
                            b.location.clone(),
                            format!(
                                "`{}.{}` and `{}.{}` are both mutable `{}` accounts; the same \
                                 account can be passed twice. Add `constraint = {}.key() != {}.key()`",
                                s.name,
                                a.name,
                                s.name,
                                b.name,
                                a.ty.data_type().unwrap_or_default(),
                                a.name,
                                b.name
                            ),
                        ));
                    }
                }
            }
        }
        out
    }
}
