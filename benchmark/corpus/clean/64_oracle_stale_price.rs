// Clean counterpart of known-gaps/64_oracle_stale_price.rs: same shape, bug fixed.
// Prices older than 60 seconds are rejected.
use anchor_lang::prelude::*;

const MAX_AGE_SECONDS: i64 = 60;

pub fn liquidate(ctx: Context<Liquidate>) -> Result<()> {
    let message = &ctx.accounts.price_update.price_message;
    let now = Clock::get()?.unix_timestamp;
    require!(now - message.publish_time <= MAX_AGE_SECONDS, ErrorCode::StalePrice);
    let price = message.price;
    let obligation = &mut ctx.accounts.obligation;
    require!(obligation.debt as i64 > obligation.collateral as i64 * price, ErrorCode::Healthy);
    obligation.liquidated = true;
    Ok(())
}

#[derive(Accounts)]
pub struct Liquidate<'info> {
    pub liquidator: Signer<'info>,
    #[account(mut, has_one = price_update)]
    pub obligation: Account<'info, Obligation>,
    pub price_update: Account<'info, PriceUpdateV2>,
}
