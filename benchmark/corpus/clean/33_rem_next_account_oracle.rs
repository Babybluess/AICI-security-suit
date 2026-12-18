// Clean counterpart of vulnerable/33_rem_next_account_oracle.rs: same shape, bug fixed.
// The oracle is a declared, typed account pinned to the obligation's oracle.
use anchor_lang::prelude::*;

pub fn liquidate(ctx: Context<Liquidate>) -> Result<()> {
    let price = ctx.accounts.oracle.price;
    let obligation = &mut ctx.accounts.obligation;
    require!(obligation.debt > obligation.collateral * price, ErrorCode::Healthy);
    obligation.liquidated = true;
    Ok(())
}

#[derive(Accounts)]
pub struct Liquidate<'info> {
    pub liquidator: Signer<'info>,
    #[account(mut, has_one = oracle)]
    pub obligation: Account<'info, Obligation>,
    pub oracle: Account<'info, PriceFeed>,
}
