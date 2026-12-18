// Only `stake` is a PDA: the caller can pass that same PDA as `other`, and
// the merge doubles its amount.
use anchor_lang::prelude::*;

pub fn merge(ctx: Context<Merge>) -> Result<()> {
    let total = ctx.accounts.stake.amount + ctx.accounts.other.amount;
    ctx.accounts.other.amount = 0;
    ctx.accounts.stake.amount = total;
    Ok(())
}

#[derive(Accounts)]
pub struct Merge<'info> {
    pub owner: Signer<'info>,
    #[account(mut, seeds = [b"stake", owner.key().as_ref()], bump)]
    pub stake: Account<'info, StakeEntry>,
    #[account(mut, has_one = owner)]
    pub other: Account<'info, StakeEntry>, // ballast-expect: SOL-DUP-006
}
