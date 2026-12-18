//! Name heuristics shared by several rules. The MVP has no type resolution, so
//! the role of a raw account is guessed from its field name.

const AUTHORITY_WORDS: &[&str] = &[
    "authority",
    "admin",
    "owner",
    "operator",
    "manager",
    "governor",
    "signer",
    "upgrader",
];

const SYSVAR_NAMES: &[&str] = &[
    "rent",
    "clock",
    "instructions",
    "instructions_sysvar",
    "ix_sysvar",
    "slot_hashes",
    "recent_blockhashes",
    "stake_history",
    "epoch_schedule",
];

/// `authority`, `pool_admin`, `new_owner` ... but not `owner_token_account`.
pub fn is_authority_like(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    AUTHORITY_WORDS
        .iter()
        .any(|w| n == *w || n.ends_with(&format!("_{w}")))
}

/// `token_program`, `program`, `cpi_program` ...
pub fn is_program_like(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n == "program" || n.ends_with("_program")
}

pub fn is_sysvar_like(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("sysvar") || n.ends_with("_sysvar") || SYSVAR_NAMES.contains(&n.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heuristics() {
        assert!(is_authority_like("authority"));
        assert!(is_authority_like("pool_admin"));
        assert!(!is_authority_like("owner_token_account"));
        assert!(is_program_like("token_program"));
        assert!(!is_program_like("programmer"));
        assert!(is_sysvar_like("clock"));
        assert!(is_sysvar_like("instructions_sysvar"));
    }
}
