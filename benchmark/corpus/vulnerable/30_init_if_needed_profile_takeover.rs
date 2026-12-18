// `init_if_needed` plus an unconditional write of `authority`: registering a
// handle that already exists hands the existing profile to the caller.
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
    #[account(init_if_needed, payer = payer, space = 8 + Profile::LEN, seeds = [b"profile", handle.as_bytes()], bump)]
    pub profile: Account<'info, Profile>, // ballast-expect: SOL-INIT-007
    pub system_program: Program<'info, System>,
}
