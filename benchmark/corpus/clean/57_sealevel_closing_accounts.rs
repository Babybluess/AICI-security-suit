// Clean counterpart of known-gaps/57_sealevel_closing_accounts.rs: same shape, bug fixed.
// Anchor's `close` zeroes the data, writes the closed discriminator and moves
// the lamports in one step.
use anchor_lang::prelude::*;

pub fn close(_ctx: Context<Close>) -> Result<()> {
    Ok(())
}

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(mut, has_one = destination, close = destination)]
    pub account: Account<'info, Data>,
    #[account(mut)]
    pub destination: Signer<'info>,
}
