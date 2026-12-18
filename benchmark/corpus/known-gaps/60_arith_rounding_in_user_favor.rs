// Shares to burn are rounded down: withdrawing a small amount many times
// burns zero shares while still paying out tokens.
use anchor_lang::prelude::*;

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let burn = amount * vault.total_shares / vault.total_assets; // ballast-expect: SOL-ARITH-001
    ctx.accounts.position.shares -= burn;
    vault.total_shares -= burn;
    vault.total_assets -= amount;
    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub owner: Signer<'info>,
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    #[account(mut, has_one = owner)]
    pub position: Account<'info, Position>,
}
