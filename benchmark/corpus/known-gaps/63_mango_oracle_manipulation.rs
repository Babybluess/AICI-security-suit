// Reduced reproduction of the Mango Markets exploit (October 2022). Collateral
// is valued at the oracle's spot price of a thin market, with no TWAP, no
// confidence check and no position limit: pumping the spot price raised the
// attacker's borrowing power. Economic attack: no account check is missing.
// Sources: Blockworks and Cointelegraph reports. Rewritten, no code copied.
use anchor_lang::prelude::*;

pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
    let price = ctx.accounts.oracle.price; // ballast-expect: SOL-ORC-010
    let account = &mut ctx.accounts.account;
    let collateral_value = account.perp_position as u128 * price as u128;
    require!(collateral_value >= amount as u128 * 2, ErrorCode::Undercollateralized);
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
