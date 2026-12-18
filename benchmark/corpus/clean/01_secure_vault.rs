// Same shape as the vulnerable vault, with every check in place.
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = authority, seeds = [b"vault", authority.key().as_ref()], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    #[account(mut, token::authority = vault)]
    pub vault_tokens: Account<'info, TokenAccount>,
    #[account(mut, constraint = user_tokens.key() != vault_tokens.key() @ ErrorCode::SameAccount)]
    pub user_tokens: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    /// CHECK: lamport destination only, never read
    #[account(mut, address = vault.fee_receiver)]
    pub fee_receiver: UncheckedAccount<'info>,
}
