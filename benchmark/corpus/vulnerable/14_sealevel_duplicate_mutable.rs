// Both accounts are written; passing the same account twice lets the second
// write silently overwrite the first.
// Pattern: coral-xyz/sealevel-attacks 6-duplicate-mutable-accounts (repo has no license: rewritten from scratch, no code copied).
use anchor_lang::prelude::*;

pub fn update(ctx: Context<Update>, a: u64, b: u64) -> Result<()> {
    ctx.accounts.user_a.data = a;
    ctx.accounts.user_b.data = b;
    Ok(())
}

#[derive(Accounts)]
pub struct Update<'info> {
    #[account(mut)]
    pub user_a: Account<'info, User>,
    #[account(mut)]
    pub user_b: Account<'info, User>, // ballast-expect: SOL-DUP-006
}
