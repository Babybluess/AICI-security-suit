// Clean counterpart of known-gaps/60_arith_rounding_in_user_favor.rs: same shape, bug fixed.
// Shares to burn are rounded up, in the protocol's favour.
use anchor_lang::prelude::*;

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let numerator = amount as u128 * vault.total_shares as u128;
    let burn = u64::try_from(numerator.div_ceil(vault.total_assets as u128)).map_err(|_| ErrorCode::MathOverflow)?;
    ctx.accounts.position.shares = ctx.accounts.position.shares.checked_sub(burn).ok_or(ErrorCode::Insufficient)?;
    vault.total_shares -= burn;
    vault.total_assets -= amount;
    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub owner: Signer<'info>,
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    #[account(mut, has_one = owner)]
    pub position: Account<'info, Position>,
}
