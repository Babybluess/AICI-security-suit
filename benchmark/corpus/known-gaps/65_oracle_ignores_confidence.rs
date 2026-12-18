// The price is used without its confidence interval: during volatility the
// oracle reports a wide band and the midpoint lets borrowers over-borrow.
use anchor_lang::prelude::*;

pub fn max_borrow(ctx: Context<MaxBorrow>) -> Result<()> {
    let feed = &ctx.accounts.price_feed;
    let price = feed.aggregate.price; // ballast-expect: SOL-ORC-010
    let obligation = &mut ctx.accounts.obligation;
    obligation.borrow_limit = obligation.collateral * price as u64 * 8 / 10;
    Ok(())
}

#[derive(Accounts)]
pub struct MaxBorrow<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner, has_one = price_feed)]
    pub obligation: Account<'info, Obligation>,
    pub price_feed: Account<'info, PriceFeed>,
}
