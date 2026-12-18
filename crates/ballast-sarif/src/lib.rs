//! SARIF 2.1.0 output, so findings show up in GitHub code scanning.

use ballast_core::{Finding, RuleMeta, Severity};
use serde_json::{json, Value};
use std::path::Path;

/// Build a SARIF log. `root` makes file paths relative, as GitHub expects
/// paths relative to the repository root.
pub fn to_sarif(findings: &[Finding], rules: &[RuleMeta], root: &Path, version: &str) -> Value {
    let rule_defs: Vec<Value> = rules
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "name": r.id,
                "shortDescription": { "text": r.title },
                "fullDescription": { "text": r.description },
                "defaultConfiguration": { "level": level(r.severity) },
                "properties": {
                    "security-severity": security_severity(r.severity),
                    "tags": ["security", "solana"]
                }
            })
        })
        .collect();

    let results: Vec<Value> = findings
        .iter()
        .map(|f| {
            let path = f
                .location
                .file
                .strip_prefix(root)
                .unwrap_or(&f.location.file)
                .to_string_lossy()
                .replace('\\', "/");
            json!({
                "ruleId": f.rule_id,
                "level": level(f.severity),
                "message": { "text": f.message },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": path },
                        "region": { "startLine": f.location.line, "startColumn": f.location.column }
                    }
                }]
            })
        })
        .collect();

    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "ballast",
                    "version": version,
                    "informationUri": "https://github.com/Babybluess/AICI-security-suit",
                    "rules": rule_defs
                }
            },
            "results": results
        }]
    })
}

fn level(s: Severity) -> &'static str {
    match s {
        Severity::Critical | Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low => "note",
    }
}

/// GitHub maps this 0–10 score to its own severity labels.
fn security_severity(s: Severity) -> &'static str {
    match s {
        Severity::Critical => "9.5",
        Severity::High => "8.0",
        Severity::Medium => "5.5",
        Severity::Low => "3.0",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ballast_core::Location;
    use std::path::PathBuf;

    #[test]
    fn relative_paths_and_levels() {
        let f = Finding {
            rule_id: "SOL-AUTH-001",
            severity: Severity::Critical,
            title: "t",
            message: "m".into(),
            location: Location {
                file: PathBuf::from("/repo/programs/a/src/lib.rs"),
                line: 3,
                column: 5,
            },
        };
        let v = to_sarif(&[f], &[], Path::new("/repo"), "0.1.0");
        let r = &v["runs"][0]["results"][0];
        assert_eq!(r["level"], "error");
        assert_eq!(
            r["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
            "programs/a/src/lib.rs"
        );
    }
}
