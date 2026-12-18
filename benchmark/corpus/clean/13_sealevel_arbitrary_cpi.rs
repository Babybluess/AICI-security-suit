// Clean counterpart of vulnerable/13_sealevel_arbitrary_cpi.rs: same shape, bug fixed.
// The token program is a typed `Program`, so its id is checked.
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, Transfer};

pub fn pay(ctx: Context<Pay>, amount: u64) -> Result<()> {
    let accounts = Transfer {
        from: ctx.accounts.source.to_account_info(),
        to: ctx.accounts.destination.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
    };
    token::transfer(CpiContext::new(ctx.accounts.token_program.to_account_info(), accounts), amount)
}

#[derive(Accounts)]
pub struct Pay<'info> {
    #[account(mut)]
    pub source: Account<'info, TokenAccount>,
    #[account(mut, constraint = destination.key() != source.key())]
    pub destination: Account<'info, TokenAccount>,
    pub authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
}
