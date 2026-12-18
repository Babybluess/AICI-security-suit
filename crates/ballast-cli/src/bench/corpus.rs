//! Loading a labelled corpus.
//!
//! Every `.rs` file under the corpus root is a case. Expected findings are
//! marked on the line where they must be reported:
//!
//! ```text
//! pub authority: AccountInfo<'info>, // ballast-expect: SOL-AUTH-001
//! ```
//!
//! Several ids can be listed, separated by commas. A file with no markers is a
//! clean case: every finding in it counts as a false positive.

use anyhow::{bail, Context, Result};
use std::collections::BTreeSet;
use std::path::{Component, Path};

const MARKER: &str = "ballast-expect:";

/// A finding or a label inside one case: `(line, rule id)`.
pub type Hit = (usize, String);

/// One benchmark case with its labels and the analyzer's findings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    /// Path relative to the corpus root, always with `/` separators, so
    /// reports are identical on every machine.
    pub id: String,
    /// First directory under the corpus root (`vulnerable`, `clean`,
    /// `known-gaps`, ...), or `.` for a file at the root.
    pub folder: String,
    pub expected: BTreeSet<Hit>,
    pub actual: BTreeSet<Hit>,
}

/// Read, label and scan every case under `corpus` (a directory or one file).
/// Cases are returned sorted by path.
pub fn load(corpus: &Path) -> Result<Vec<Case>> {
    let files = ballast_parser::rust_files(corpus);
    if files.is_empty() {
        bail!("no .rs files under {}", corpus.display());
    }
    files.iter().map(|file| load_case(corpus, file)).collect()
}

fn load_case(corpus: &Path, file: &Path) -> Result<Case> {
    let src =
        std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
    let expected =
        parse_labels(&src).with_context(|| format!("bad label in {}", file.display()))?;
    let model = ballast_parser::parse_source(file, &src)
        .with_context(|| format!("parsing {}", file.display()))?;
    let actual = ballast_rules::run_all(&model)
        .into_iter()
        .map(|f| (f.location.line, f.rule_id.to_string()))
        .collect();

    let rel = match file.strip_prefix(corpus) {
        Ok(rel) if !rel.as_os_str().is_empty() => rel,
        // `corpus` is the file itself.
        _ => Path::new(file.file_name().unwrap_or(file.as_os_str())),
    };
    Ok(Case {
        id: slash_path(rel),
        folder: folder_of(rel),
        expected,
        actual,
    })
}

/// Collect every `ballast-expect:` label in a source file.
///
/// Labels are strict on purpose: a typo in a rule id would otherwise become a
/// silent false negative that nobody can explain.
pub fn parse_labels(src: &str) -> Result<BTreeSet<Hit>> {
    let mut out = BTreeSet::new();
    for (index, line) in src.lines().enumerate() {
        let Some(pos) = line.find(MARKER) else {
            continue;
        };
        let line_no = index + 1;
        let list = line[pos + MARKER.len()..].trim();
        if list.is_empty() {
            bail!("line {line_no}: `{MARKER}` is followed by no rule id");
        }
        for id in list.split(',').map(str::trim) {
            if !is_valid_rule_id(id) {
                bail!("line {line_no}: `{id}` is not a rule id (expected e.g. SOL-AUTH-001)");
            }
            out.insert((line_no, id.to_string()));
        }
    }
    Ok(out)
}

/// `SOL-AUTH-001`, `AI-TYPE-003`: upper-case letters and digits in at least
/// two dash-separated parts.
fn is_valid_rule_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('-').collect();
    parts.len() >= 2
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        })
}

fn slash_path(rel: &Path) -> String {
    rel.components()
        .filter_map(|c| match c {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn folder_of(rel: &Path) -> String {
    let mut parts = rel.components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(first)), Some(_)) => first.to_string_lossy().into_owned(),
        _ => String::from("."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_and_multiple_labels() {
        let src =
            "a\nb // ballast-expect: SOL-AUTH-001\nc // ballast-expect: SOL-OWN-002, SOL-SYS-012\n";
        let labels = parse_labels(src).unwrap();
        let expected: BTreeSet<Hit> = [
            (2, "SOL-AUTH-001".to_string()),
            (3, "SOL-OWN-002".to_string()),
            (3, "SOL-SYS-012".to_string()),
        ]
        .into();
        assert_eq!(labels, expected);
    }

    #[test]
    fn rejects_malformed_labels() {
        for bad in [
            "x // ballast-expect:",
            "x // ballast-expect: sol-auth-001",
            "x // ballast-expect: SOL-AUTH-001,",
            "x // ballast-expect: SOL-AUTH-001 because admin",
            "x // ballast-expect: AUTH",
        ] {
            assert!(parse_labels(bad).is_err(), "accepted `{bad}`");
        }
    }

    #[test]
    fn folders_and_ids_are_portable() {
        let rel = Path::new("vulnerable").join("01_case.rs");
        assert_eq!(slash_path(&rel), "vulnerable/01_case.rs");
        assert_eq!(folder_of(&rel), "vulnerable");
        assert_eq!(folder_of(Path::new("root.rs")), ".");
    }
}
