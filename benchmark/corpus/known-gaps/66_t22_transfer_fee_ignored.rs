// Deposits credit `amount`, but a Token-2022 mint with a transfer fee
// delivers less to the vault: every deposit makes the pool less solvent.
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let accounts = TransferChecked {
        from: ctx.accounts.user_tokens.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    let cpi = CpiContext::new(ctx.accounts.token_program.to_account_info(), accounts);
    token_interface::transfer_checked(cpi, amount, ctx.accounts.mint.decimals)?;
    ctx.accounts.position.deposited += amount; // ballast-expect: SOL-T22-011
    Ok(())
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    pub user: Signer<'info>,
    #[account(mut, has_one = user)]
    pub position: Account<'info, Position>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::authority = user)]
    pub user_tokens: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, token::mint = mint)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}
