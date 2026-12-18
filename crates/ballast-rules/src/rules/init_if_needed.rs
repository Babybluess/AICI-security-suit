use ballast_core::{Finding, ProgramModel, Rule, RuleMeta, Severity};

/// SOL-INIT-007: `init_if_needed` lets an instruction run on an account that
/// already exists. Without checks on the existing state it enables
/// re-initialisation attacks.
pub struct InitIfNeeded;

impl Rule for InitIfNeeded {
    fn meta(&self) -> RuleMeta {
        RuleMeta {
            id: "SOL-INIT-007",
            title: "`init_if_needed` may allow re-initialization",
            severity: Severity::Medium,
            description:
                "With `init_if_needed` the handler must not overwrite state of an account \
                          that already existed. Prefer separate init and update instructions.",
        }
    }

    fn check(&self, model: &ProgramModel) -> Vec<Finding> {
        model
            .accounts_structs
            .iter()
            .flat_map(|s| s.fields.iter().map(move |f| (s, f)))
            .filter(|(_, f)| f.attrs.init_if_needed)
            .map(|(s, f)| {
                self.finding(
                    f.location.clone(),
                    format!(
                        "`{}.{}` uses `init_if_needed`; check the handler cannot reset an \
                         existing account's state",
                        s.name, f.name
                    ),
                )
            })
            .collect()
    }
}
