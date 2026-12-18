// The price account is typed and pinned, but its publish time is never
// checked: during an oracle outage a days-old price is still used.
use anchor_lang::prelude::*;

pub fn liquidate(ctx: Context<Liquidate>) -> Result<()> {
    let price = ctx.accounts.price_update.price_message.price; // ballast-expect: SOL-ORC-010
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
