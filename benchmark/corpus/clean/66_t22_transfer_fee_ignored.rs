// Clean counterpart of known-gaps/66_t22_transfer_fee_ignored.rs: same shape, bug fixed.
// The amount credited is what the vault actually received.
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let before = ctx.accounts.vault.amount;
    let accounts = TransferChecked {
        from: ctx.accounts.user_tokens.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    let cpi = CpiContext::new(ctx.accounts.token_program.to_account_info(), accounts);
    token_interface::transfer_checked(cpi, amount, ctx.accounts.mint.decimals)?;
    ctx.accounts.vault.reload()?;
    let received = ctx.accounts.vault.amount - before;
    ctx.accounts.position.deposited += received;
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
