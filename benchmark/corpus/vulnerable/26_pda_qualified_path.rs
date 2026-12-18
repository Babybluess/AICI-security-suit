// Non-canonical bump again, written with a fully qualified path: the caller
// picks the bump and so picks which ticket PDA is accepted.
use anchor_lang::prelude::*;

pub fn redeem(ctx: Context<Redeem>, nonce: u64, bump: u8) -> Result<()> {
    let seeds: &[&[u8]] = &[b"ticket", &nonce.to_le_bytes(), &[bump]];
    let ticket = solana_program::pubkey::Pubkey::create_program_address(seeds, ctx.program_id) // ballast-expect: SOL-PDA-005
        .map_err(|_| error!(ErrorCode::BadSeeds))?;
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
