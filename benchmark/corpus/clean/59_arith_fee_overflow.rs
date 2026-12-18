// Clean counterpart of known-gaps/59_arith_fee_overflow.rs: same shape, bug fixed.
// The product is computed in u128 and every step is checked.
use anchor_lang::prelude::*;

pub fn swap(ctx: Context<Swap>, amount: u64) -> Result<()> {
    let fee = (amount as u128)
        .checked_mul(ctx.accounts.pool.fee_bps as u128)
        .and_then(|x| u64::try_from(x / 10_000).ok())
        .ok_or(ErrorCode::MathOverflow)?;
    let pool = &mut ctx.accounts.pool;
    pool.fees_collected = pool.fees_collected.checked_add(fee).ok_or(ErrorCode::MathOverflow)?;
    pool.reserve_in = pool.reserve_in.checked_add(amount - fee).ok_or(ErrorCode::MathOverflow)?;
    Ok(())
}

#[derive(Accounts)]
pub struct Swap<'info> {
    pub user: Signer<'info>,
    #[account(mut)]
    pub pool: Account<'info, Pool>,
}
