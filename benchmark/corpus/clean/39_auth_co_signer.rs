// Clean counterpart of vulnerable/39_auth_co_signer.rs: same shape, bug fixed.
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
    pub co_signer: Signer<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}
