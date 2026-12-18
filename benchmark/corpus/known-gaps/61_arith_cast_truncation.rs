// The debt value is computed in u128 and then cast with `as u64`, which drops
// the high bits: a large enough borrow is recorded as a tiny debt.
use anchor_lang::prelude::*;

pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
    let value = amount as u128 * ctx.accounts.reserve.price as u128;
    ctx.accounts.obligation.debt_value += value as u64; // ballast-expect: SOL-ARITH-001
    ctx.accounts.reserve.borrowed += amount;
    Ok(())
}

#[derive(Accounts)]
pub struct Borrow<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner)]
    pub obligation: Account<'info, Obligation>,
    #[account(mut)]
    pub reserve: Account<'info, Reserve>,
}
