// Clean counterpart of vulnerable/19_crema_fake_tick.rs: same shape, bug fixed.
// The tick account must be owned by this program.
use anchor_lang::prelude::*;

pub fn claim_fee(ctx: Context<ClaimFee>) -> Result<()> {
    let tick = Tick::try_from_slice(&ctx.accounts.tick.data.borrow())?;
    require_keys_eq!(tick.pool, ctx.accounts.pool.key());
    let fee = tick.fee_growth_outside * ctx.accounts.position.liquidity;
    ctx.accounts.position.fee_owed += fee;
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimFee<'info> {
    pub owner: Signer<'info>,
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = owner, has_one = pool)]
    pub position: Account<'info, Position>,
    /// CHECK: owned by this program, parsed in the handler
    #[account(owner = crate::ID)]
    pub tick: AccountInfo<'info>,
}
