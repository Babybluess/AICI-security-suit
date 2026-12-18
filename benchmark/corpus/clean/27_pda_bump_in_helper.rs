// Clean counterpart of vulnerable/27_pda_bump_in_helper.rs: same shape, bug fixed.
// The helper uses the canonical bump stored when the escrow was created with
// `find_program_address`. Still uses `create_program_address`, which the
// current rule cannot tell apart (see the rule's known weaknesses).
use anchor_lang::prelude::*;

fn escrow_address(maker: &Pubkey, bump: u8, program_id: &Pubkey) -> Result<Pubkey> {
    Pubkey::create_program_address(&[b"escrow", maker.as_ref(), &[bump]], program_id)
        .map_err(|_| error!(ErrorCode::BadSeeds))
}

pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
    let expected = escrow_address(&ctx.accounts.maker.key(), ctx.accounts.escrow.bump, ctx.program_id)?;
    require_keys_eq!(expected, ctx.accounts.escrow.key());
    ctx.accounts.escrow.cancelled = true;
    Ok(())
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    pub maker: Signer<'info>,
    #[account(mut, has_one = maker)]
    pub escrow: Account<'info, Escrow>,
}
