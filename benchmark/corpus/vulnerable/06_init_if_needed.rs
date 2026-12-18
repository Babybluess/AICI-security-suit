// `init_if_needed` plus an unconditional write lets anyone reset an existing
// user's position to zero debt.
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + Position::LEN,
        seeds = [b"position", user.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>, // ballast-expect: SOL-INIT-007
    /// CHECK: only used for seeds
    #[account(seeds = [b"user", user.key().as_ref()], bump)]
    pub user: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn open(ctx: Context<OpenPosition>) -> Result<()> {
    ctx.accounts.position.debt = 0;
    Ok(())
}
