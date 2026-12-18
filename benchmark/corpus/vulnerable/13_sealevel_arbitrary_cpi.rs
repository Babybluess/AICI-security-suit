// The token program is whatever the caller passes, so the "transfer" can go
// to a program that just returns Ok.
// Pattern: coral-xyz/sealevel-attacks 5-arbitrary-cpi (repo has no license: rewritten from scratch, no code copied).
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;

pub fn pay(ctx: Context<Pay>, amount: u64) -> Result<()> {
    let ix = spl_token::instruction::transfer(
        ctx.accounts.token_program.key,
        ctx.accounts.source.to_account_info().key,
        ctx.accounts.destination.to_account_info().key,
        ctx.accounts.authority.key,
        &[],
        amount,
    )?;
    invoke(
        &ix,
        &[
            ctx.accounts.source.to_account_info(),
            ctx.accounts.destination.to_account_info(),
            ctx.accounts.authority.to_account_info(),
        ],
    )?;
    Ok(())
}

#[derive(Accounts)]
pub struct Pay<'info> {
    #[account(mut)]
    pub source: Account<'info, TokenAccount>,
    #[account(mut, constraint = destination.key() != source.key())]
    pub destination: Account<'info, TokenAccount>,
    pub authority: Signer<'info>,
    /// CHECK: forwarded to the CPI
    pub token_program: AccountInfo<'info>, // ballast-expect: SOL-CPI-004
}
