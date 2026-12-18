// Clean counterpart of vulnerable/26_pda_qualified_path.rs: same shape, bug fixed.
// The canonical bump is derived instead of taken from the caller.
use anchor_lang::prelude::*;

pub fn redeem(ctx: Context<Redeem>, nonce: u64) -> Result<()> {
    let seeds: &[&[u8]] = &[b"ticket", &nonce.to_le_bytes()];
    let (ticket, _bump) = solana_program::pubkey::Pubkey::find_program_address(seeds, ctx.program_id);
    require_keys_eq!(ticket, ctx.accounts.ticket.key());
    ctx.accounts.ticket.redeemed = true;
    Ok(())
}

#[derive(Accounts)]
pub struct Redeem<'info> {
    pub holder: Signer<'info>,
    #[account(mut)]
    pub ticket: Account<'info, Ticket>,
}
