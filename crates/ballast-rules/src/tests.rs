use super::run_all;
use std::path::Path;

fn ids(src: &str) -> Vec<&'static str> {
    let model = ballast_parser::parse_source(Path::new("t.rs"), src).expect("parse");
    run_all(&model).into_iter().map(|f| f.rule_id).collect()
}

#[test]
fn flags_unchecked_authority() {
    let found = ids(r#"
#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, has_one = admin)]
    pub config: Account<'info, Config>,
    /// CHECK: admin
    pub admin: AccountInfo<'info>,
}
"#);
    assert_eq!(found, vec!["SOL-AUTH-001"]);
}

#[test]
fn signer_types_are_clean() {
    let found = ids(r#"
#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, has_one = admin)]
    pub config: Account<'info, Config>,
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub clock: Sysvar<'info, Clock>,
}
"#);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn flags_raw_program_and_sysvar() {
    let found = ids(r#"
#[derive(Accounts)]
pub struct Verify<'info> {
    pub payer: Signer<'info>,
    /// CHECK: cpi target
    pub token_program: UncheckedAccount<'info>,
    /// CHECK: sysvar
    pub instructions: AccountInfo<'info>,
}
"#);
    assert_eq!(found, vec!["SOL-CPI-004", "SOL-SYS-012"]);
}

#[test]
fn pinned_addresses_are_clean() {
    let found = ids(r#"
#[derive(Accounts)]
pub struct Verify<'info> {
    /// CHECK: pinned
    #[account(address = spl_token::ID)]
    pub token_program: UncheckedAccount<'info>,
    /// CHECK: pinned
    #[account(address = sysvar::instructions::ID)]
    pub instructions: AccountInfo<'info>,
    /// CHECK: owner checked
    #[account(owner = oracle::ID)]
    pub price_feed: AccountInfo<'info>,
}
"#);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn duplicate_mutable_needs_key_guard() {
    let bad = ids(r#"
#[derive(Accounts)]
pub struct Transfer<'info> {
    #[account(mut)]
    pub from: Account<'info, Wallet>,
    #[account(mut)]
    pub to: Account<'info, Wallet>,
    pub owner: Signer<'info>,
}
"#);
    assert_eq!(bad, vec!["SOL-DUP-006"]);

    let good = ids(r#"
#[derive(Accounts)]
pub struct Transfer<'info> {
    #[account(mut)]
    pub from: Account<'info, Wallet>,
    #[account(mut, constraint = from.key() != to.key() @ ErrorCode::SameAccount)]
    pub to: Account<'info, Wallet>,
    pub owner: Signer<'info>,
}
"#);
    assert!(good.is_empty(), "{good:?}");
}

#[test]
fn body_rules() {
    let found = ids(r#"
pub fn handler(ctx: Context<Route>, bump: u8) -> Result<()> {
    for acc in ctx.remaining_accounts.iter() { let _ = acc; }
    let _pda = Pubkey::create_program_address(&[b"v", &[bump]], ctx.program_id);
    Ok(())
}
"#);
    assert_eq!(found, vec!["SOL-REM-009", "SOL-PDA-005"]);
}
