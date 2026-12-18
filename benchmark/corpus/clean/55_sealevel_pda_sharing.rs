// Clean counterpart of known-gaps/55_sealevel_pda_sharing.rs: same shape, bug fixed.
// The signing PDA is derived from the withdraw destination, so each pool has
// its own signer.
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

pub fn withdraw_tokens(ctx: Context<WithdrawTokens>) -> Result<()> {
    let amount = ctx.accounts.vault.amount;
    let bump = [ctx.accounts.pool.bump];
    let seeds: &[&[u8]] = &[ctx.accounts.pool.withdraw_destination.as_ref(), &bump];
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
