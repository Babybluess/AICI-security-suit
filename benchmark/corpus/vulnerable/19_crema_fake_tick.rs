// Reduced reproduction of the Crema Finance exploit (July 2022). The tick
// account is parsed by hand and only a field inside its data is compared, not
// the account's owner, so a fake tick with huge accumulated fees let the
// attacker claim the pool's tokens.
// Source: CertiK incident analysis. Rewritten, no code copied.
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
    /// CHECK: parsed in the handler; `tick.pool` is compared there
    pub tick: AccountInfo<'info>, // ballast-expect: SOL-OWN-002
}
