// Clean counterpart of vulnerable/21_auth_renamed_role.rs: same shape, bug fixed.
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
    pub withdrawer: Signer<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}
