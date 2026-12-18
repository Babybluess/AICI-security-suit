// Clean counterpart of vulnerable/34_rem_indexed_target.rs: same shape, bug fixed.
// The target is still taken from remaining_accounts, but its key must be the
// claimant's registered wallet. The current rule flags any read, so this case
// measures that known weakness.
use anchor_lang::prelude::*;

pub fn payout(ctx: Context<Payout>) -> Result<()> {
    let target = &ctx.remaining_accounts[0];
    require_keys_eq!(target.key(), ctx.accounts.claim.wallet, ErrorCode::WrongWallet);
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
