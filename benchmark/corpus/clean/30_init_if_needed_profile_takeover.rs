// Clean counterpart of vulnerable/30_init_if_needed_profile_takeover.rs: same shape, bug fixed.
// `init` fails if the profile already exists.
use anchor_lang::prelude::*;

pub fn register(ctx: Context<Register>, _handle: String) -> Result<()> {
    ctx.accounts.profile.authority = ctx.accounts.payer.key();
    Ok(())
}

#[derive(Accounts)]
#[instruction(handle: String)]
pub struct Register<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(init, payer = payer, space = 8 + Profile::LEN, seeds = [b"profile", handle.as_bytes()], bump)]
    pub profile: Account<'info, Profile>,
    pub system_program: Program<'info, System>,
}
