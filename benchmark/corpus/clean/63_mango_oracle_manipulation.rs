// Clean counterpart of known-gaps/63_mango_oracle_manipulation.rs: same shape, bug fixed.
// Collateral uses the lower of spot and a time-weighted price, rejects wide
// confidence intervals, and is capped per market.
use anchor_lang::prelude::*;

pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
    let oracle = &ctx.accounts.oracle;
    require!(oracle.confidence * 50 <= oracle.price, ErrorCode::PriceUncertain);
    let price = oracle.price.min(oracle.twap);
    let account = &mut ctx.accounts.account;
    let collateral_value = account.perp_position as u128 * price as u128;
    let capped = collateral_value.min(ctx.accounts.group.max_collateral_value as u128);
    require!(capped >= amount as u128 * 2, ErrorCode::Undercollateralized);
    account.borrowed += amount;
    Ok(())
}

#[derive(Accounts)]
pub struct Borrow<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner, has_one = group)]
    pub account: Account<'info, MarginAccount>,
    #[account(has_one = oracle)]
    pub group: Account<'info, Group>,
    pub oracle: Account<'info, OraclePrice>,
}
