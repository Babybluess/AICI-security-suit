// Rewards come from a stats account that is parsed by hand and never
// owner-checked: a forged account with huge `points` drains the pool.
use anchor_lang::prelude::*;

pub fn claim(ctx: Context<Claim>) -> Result<()> {
    let stats = UserStats::try_from_slice(&ctx.accounts.user_stats.data.borrow())?;
    require_keys_eq!(stats.user, ctx.accounts.user.key());
    ctx.accounts.reward_pool.remaining -= stats.points;
    Ok(())
}

#[derive(Accounts)]
pub struct Claim<'info> {
    pub user: Signer<'info>,
    #[account(mut)]
    pub reward_pool: Account<'info, RewardPool>,
    /// CHECK: deserialized in the handler
    pub user_stats: UncheckedAccount<'info>, // ballast-expect: SOL-OWN-002
}
