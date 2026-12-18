// The PDA check lives in a helper that takes the bump from instruction data,
// so a non-canonical escrow address passes.
use anchor_lang::prelude::*;

fn escrow_address(maker: &Pubkey, bump: u8, program_id: &Pubkey) -> Result<Pubkey> {
    Pubkey::create_program_address(&[b"escrow", maker.as_ref(), &[bump]], program_id) // ballast-expect: SOL-PDA-005
        .map_err(|_| error!(ErrorCode::BadSeeds))
}

pub fn cancel(ctx: Context<Cancel>, bump: u8) -> Result<()> {
    let expected = escrow_address(&ctx.accounts.maker.key(), bump, ctx.program_id)?;
    require_keys_eq!(expected, ctx.accounts.escrow.key());
    ctx.accounts.escrow.cancelled = true;
    Ok(())
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    pub maker: Signer<'info>,
    #[account(mut)]
    pub escrow: Account<'info, Escrow>,
}
