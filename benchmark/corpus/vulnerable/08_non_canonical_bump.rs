// The bump comes from instruction data, so several valid PDAs exist for the
// same seeds and the attacker picks one they control.
use anchor_lang::prelude::*;

pub fn claim(ctx: Context<Claim>, bump: u8) -> Result<()> {
    let user = ctx.accounts.user.key();
    let expected = Pubkey::create_program_address( // ballast-expect: SOL-PDA-005
        &[b"reward", user.as_ref(), &[bump]],
        ctx.program_id,
    )
    .map_err(|_| ErrorCode::BadPda)?;
    require_keys_eq!(expected, ctx.accounts.reward.key());
    Ok(())
}

#[derive(Accounts)]
pub struct Claim<'info> {
    pub user: Signer<'info>,
    #[account(mut)]
    pub reward: Account<'info, Reward>,
}
