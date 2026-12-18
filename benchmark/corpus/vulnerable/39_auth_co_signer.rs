// Large withdrawals need a co-signer, but `co_signer` is only matched by key
// with `has_one`: it never has to sign.
use anchor_lang::prelude::*;

pub fn large_withdraw(ctx: Context<LargeWithdraw>, amount: u64) -> Result<()> {
    **ctx.accounts.wallet.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.recipient.try_borrow_mut_lamports()? += amount;
    Ok(())
}

#[derive(Accounts)]
pub struct LargeWithdraw<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner, has_one = co_signer)]
    pub wallet: Account<'info, Wallet>,
    /// CHECK: matched through has_one
    pub co_signer: AccountInfo<'info>, // ballast-expect: SOL-AUTH-001
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}
