// Built with `overflow-checks = false` (the release default): a huge amount
// makes `amount * fee_bps` wrap, so the swap pays almost no fee.
use anchor_lang::prelude::*;

pub fn swap(ctx: Context<Swap>, amount: u64) -> Result<()> {
    let fee = amount * ctx.accounts.pool.fee_bps as u64 / 10_000; // ballast-expect: SOL-ARITH-001
    ctx.accounts.pool.fees_collected += fee;
    ctx.accounts.pool.reserve_in += amount - fee;
    Ok(())
}

#[derive(Accounts)]
pub struct Swap<'info> {
    pub user: Signer<'info>,
    #[account(mut)]
    pub pool: Account<'info, Pool>,
}
