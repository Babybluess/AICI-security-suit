// Clean counterpart of known-gaps/65_oracle_ignores_confidence.rs: same shape, bug fixed.
// The lower bound of the confidence band is used, and wide bands are refused.
use anchor_lang::prelude::*;

pub fn max_borrow(ctx: Context<MaxBorrow>) -> Result<()> {
    let feed = &ctx.accounts.price_feed;
    let (price, conf) = (feed.aggregate.price, feed.aggregate.conf as i64);
    require!(conf * 50 <= price, ErrorCode::PriceUncertain);
    let obligation = &mut ctx.accounts.obligation;
    obligation.borrow_limit = obligation.collateral * (price - conf) as u64 * 8 / 10;
    Ok(())
}

#[derive(Accounts)]
pub struct MaxBorrow<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner, has_one = price_feed)]
    pub obligation: Account<'info, Obligation>,
    pub price_feed: Account<'info, PriceFeed>,
}
