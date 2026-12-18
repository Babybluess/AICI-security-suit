// The payout goes to remaining_accounts[0] without checking that it is the
// claimant's registered wallet.
use anchor_lang::prelude::*;

pub fn payout(ctx: Context<Payout>) -> Result<()> {
    let target = &ctx.remaining_accounts[0]; // ballast-expect: SOL-REM-009
    let amount = ctx.accounts.claim.amount;
    **ctx.accounts.treasury.to_account_info().try_borrow_mut_lamports()? -= amount;
    **target.try_borrow_mut_lamports()? += amount;
    ctx.accounts.claim.amount = 0;
    Ok(())
}

#[derive(Accounts)]
pub struct Payout<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner)]
    pub claim: Account<'info, Claim>,
    #[account(mut)]
    pub treasury: Account<'info, Treasury>,
}
