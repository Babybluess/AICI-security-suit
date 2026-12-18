//! Shared types for Ballast: the program IR that the parser produces and the
//! findings that rules emit.

use serde::Serialize;
use std::fmt;
use std::path::PathBuf;

/// How bad a finding is. Ordered so that `Critical > High > Medium > Low`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Low => "low",
            Severity::Medium => "medium",
            Severity::High => "high",
            Severity::Critical => "critical",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "low" => Some(Severity::Low),
            "medium" => Some(Severity::Medium),
            "high" => Some(Severity::High),
            "critical" => Some(Severity::Critical),
            _ => None,
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A source location, 1-based.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct Location {
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

/// One problem reported by a rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub rule_id: &'static str,
    pub severity: Severity,
    pub title: &'static str,
    pub message: String,
    pub location: Location,
}

/// The kind of an account field in an Anchor `#[derive(Accounts)]` struct.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "inner")]
pub enum AccountTy {
    Signer,
    /// `Account<'info, T>`; holds `T`.
    Account(String),
    /// `AccountLoader<'info, T>`; holds `T`.
    AccountLoader(String),
    /// `Program<'info, T>`; holds `T`.
    Program(String),
    /// `Interface<'info, T>` / `InterfaceAccount<'info, T>`; holds `T`.
    Interface(String),
    SystemAccount,
    /// `Sysvar<'info, T>`; holds `T`.
    Sysvar(String),
    /// Raw `AccountInfo<'info>`: Anchor performs no checks.
    AccountInfo,
    /// `UncheckedAccount<'info>`: Anchor performs no checks.
    UncheckedAccount,
    Other(String),
}

impl AccountTy {
    /// True for account types on which Anchor performs no owner, type or
    /// signer validation.
    pub fn is_unchecked(&self) -> bool {
        matches!(self, AccountTy::AccountInfo | AccountTy::UncheckedAccount)
    }

    /// The inner data type for typed accounts (`Account<T>`, `AccountLoader<T>`).
    pub fn data_type(&self) -> Option<&str> {
        match self {
            AccountTy::Account(t) | AccountTy::AccountLoader(t) => Some(t),
            _ => None,
        }
    }
}

/// Constraints parsed from `#[account(...)]`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AccountAttrs {
    pub mutable: bool,
    pub signer: bool,
    pub init: bool,
    pub init_if_needed: bool,
    pub owner: Option<String>,
    pub address: Option<String>,
    pub seeds: bool,
    pub bump: bool,
    pub has_one: Vec<String>,
    pub constraints: Vec<String>,
    pub close: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountField {
    pub name: String,
    pub ty: AccountTy,
    pub attrs: AccountAttrs,
    /// The field carries a `/// CHECK:` doc comment.
    pub has_check_doc: bool,
    pub location: Location,
}

/// An Anchor `#[derive(Accounts)]` struct: the account list of one instruction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountsStruct {
    pub name: String,
    pub fields: Vec<AccountField>,
    pub location: Location,
}

/// Facts found in function bodies that rules care about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyFactKind {
    /// `ctx.remaining_accounts` is read.
    RemainingAccounts,
    /// `Pubkey::create_program_address` is called (bump may be non-canonical).
    CreateProgramAddress,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BodyFact {
    pub kind: BodyFactKind,
    pub location: Location,
}

/// Everything the parser extracted from one program.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ProgramModel {
    pub files: Vec<PathBuf>,
    pub accounts_structs: Vec<AccountsStruct>,
    pub body_facts: Vec<BodyFact>,
}

impl ProgramModel {
    pub fn merge(&mut self, other: ProgramModel) {
        self.files.extend(other.files);
        self.accounts_structs.extend(other.accounts_structs);
        self.body_facts.extend(other.body_facts);
    }
}

/// Metadata every rule exposes, used by `ballast rules` and SARIF output.
#[derive(Debug, Clone, Copy)]
pub struct RuleMeta {
    pub id: &'static str,
    pub title: &'static str,
    pub severity: Severity,
    pub description: &'static str,
}

pub trait Rule: Send + Sync {
    fn meta(&self) -> RuleMeta;
    fn check(&self, model: &ProgramModel) -> Vec<Finding>;

    /// Helper for building a finding with this rule's metadata.
    fn finding(&self, location: Location, message: String) -> Finding {
        let meta = self.meta();
        Finding {
            rule_id: meta.id,
            severity: meta.severity,
            title: meta.title,
            message,
            location,
        }
    }
}
