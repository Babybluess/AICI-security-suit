// Rent parameters are read from a raw account whose address is never
// checked: a fake "rent" account sets the exemption threshold to zero.
// Pattern: coral-xyz/sealevel-attacks 10-sysvar-address-checking (repo has no license: rewritten from scratch, no code copied).
use anchor_lang::prelude::*;

pub fn close_if_dust(ctx: Context<CloseIfDust>) -> Result<()> {
    let rent: Rent = bincode::deserialize(&ctx.accounts.rent.data.borrow())
        .map_err(|_| error!(ErrorCode::BadRent))?;
    let info = ctx.accounts.position.to_account_info();
    if info.lamports() < rent.minimum_balance(info.data_len()) {
        ctx.accounts.position.closed = true;
    }
    Ok(())
}

#[derive(Accounts)]
pub struct CloseIfDust<'info> {
    #[account(mut)]
    pub position: Account<'info, Position>,
    /// CHECK: deserialized as Rent
    pub rent: AccountInfo<'info>, // ballast-expect: SOL-SYS-012
}
