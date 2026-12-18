// Clean counterpart of known-gaps/61_arith_cast_truncation.rs: same shape, bug fixed.
use anchor_lang::prelude::*;

pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
    let value = amount as u128 * ctx.accounts.reserve.price as u128;
    let value = u64::try_from(value).map_err(|_| ErrorCode::MathOverflow)?;
    let obligation = &mut ctx.accounts.obligation;
    obligation.debt_value = obligation.debt_value.checked_add(value).ok_or(ErrorCode::MathOverflow)?;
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
