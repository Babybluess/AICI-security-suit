// Same missing-signer bug, but the role has a name the heuristic does not know
// (`withdrawer`). Kept to measure name-based detection honestly.
use anchor_lang::prelude::*;

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    **ctx.accounts.vault.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.recipient.try_borrow_mut_lamports()? += amount;
    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = withdrawer)]
    pub vault: Account<'info, Vault>,
    /// CHECK: matched through has_one
    pub withdrawer: AccountInfo<'info>, // ballast-expect: SOL-AUTH-001
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}
