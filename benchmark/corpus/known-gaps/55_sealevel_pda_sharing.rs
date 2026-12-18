// The pool's signing PDA is derived from the mint only, so it is shared by
// every pool of that mint: a user can make it sign a transfer out of a vault
// that belongs to someone else. The current PDA rule only looks at bumps.
// Pattern: coral-xyz/sealevel-attacks 8-pda-sharing (repo has no license: rewritten from scratch, no code copied).
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

pub fn withdraw_tokens(ctx: Context<WithdrawTokens>) -> Result<()> {
    let amount = ctx.accounts.vault.amount;
    let bump = [ctx.accounts.pool.bump];
    let seeds: &[&[u8]] = &[ctx.accounts.pool.mint.as_ref(), &bump]; // ballast-expect: SOL-PDA-005
    let accounts = Transfer {
        from: ctx.accounts.vault.to_account_info(),
        to: ctx.accounts.withdraw_destination.to_account_info(),
        authority: ctx.accounts.pool.to_account_info(),
    };
    let cpi = CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), accounts, &[seeds]);
    token::transfer(cpi, amount)
}

#[derive(Accounts)]
pub struct WithdrawTokens<'info> {
    #[account(has_one = vault, has_one = withdraw_destination)]
    pub pool: Account<'info, TokenPool>,
    #[account(mut)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, constraint = withdraw_destination.key() != vault.key())]
    pub withdraw_destination: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}
