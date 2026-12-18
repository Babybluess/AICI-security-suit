// The token program is taken from the caller, so the "transfer" CPI can be
// sent to an attacker program that just returns Ok.
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = authority)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub vault_tokens: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_tokens: Account<'info, TokenAccount>, // ballast-expect: SOL-DUP-006
    /// CHECK: passed through to the CPI
    pub token_program: UncheckedAccount<'info>, // ballast-expect: SOL-CPI-004
}
