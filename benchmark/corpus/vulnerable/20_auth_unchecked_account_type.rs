// The vault authority is matched with `has_one` but declared as an
// UncheckedAccount, so anyone can name the real authority and withdraw.
use anchor_lang::prelude::*;

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    **ctx.accounts.vault.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.recipient.try_borrow_mut_lamports()? += amount;
    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = authority)]
    pub vault: Account<'info, Vault>,
    /// CHECK: matched through has_one
    pub authority: UncheckedAccount<'info>, // ballast-expect: SOL-AUTH-001
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}
