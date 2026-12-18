// Clean counterpart of vulnerable/23_own_user_stats_unchecked.rs: same shape, bug fixed.
// The stats account is typed and bound to the user.
use anchor_lang::prelude::*;

pub fn claim(ctx: Context<Claim>) -> Result<()> {
    ctx.accounts.reward_pool.remaining -= ctx.accounts.user_stats.points;
    Ok(())
}

#[derive(Accounts)]
pub struct Claim<'info> {
    pub user: Signer<'info>,
    #[account(mut)]
    pub reward_pool: Account<'info, RewardPool>,
    #[account(has_one = user)]
    pub user_stats: Account<'info, UserStats>,
}
