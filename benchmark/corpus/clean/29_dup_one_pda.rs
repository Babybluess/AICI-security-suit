// Clean counterpart of vulnerable/29_dup_one_pda.rs: same shape, bug fixed.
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
    #[account(mut, has_one = owner, constraint = other.key() != stake.key() @ ErrorCode::SameStake)]
    pub other: Account<'info, StakeEntry>,
}
