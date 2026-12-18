// Clean counterpart of vulnerable/16_sealevel_sysvar_address.rs: same shape, bug fixed.
// The rent sysvar is typed, so its address is checked.
use anchor_lang::prelude::*;

pub fn close_if_dust(ctx: Context<CloseIfDust>) -> Result<()> {
    let info = ctx.accounts.position.to_account_info();
    if info.lamports() < ctx.accounts.rent.minimum_balance(info.data_len()) {
        ctx.accounts.position.closed = true;
    }
    Ok(())
}

#[derive(Accounts)]
pub struct CloseIfDust<'info> {
    #[account(mut)]
    pub position: Account<'info, Position>,
    pub rent: Sysvar<'info, Rent>,
}
