// Clean counterpart of vulnerable/18_cashio_unanchored_collateral.rs: same shape, bug fixed.
// `arrow` is a typed account tied to the bank's collateral mint, so the chain
// is anchored to a trusted root.
use anchor_lang::prelude::*;

pub fn print_cash(ctx: Context<PrintCash>, amount: u64) -> Result<()> {
    require_keys_eq!(ctx.accounts.collateral_tokens.mint, ctx.accounts.arrow.lp_mint);
    require!(ctx.accounts.collateral_tokens.amount >= amount, ErrorCode::NotEnoughCollateral);
    ctx.accounts.bank.total_printed += amount;
    Ok(())
}

#[derive(Accounts)]
pub struct PrintCash<'info> {
    pub depositor: Signer<'info>,
    #[account(mut)]
    pub bank: Account<'info, Bank>,
    #[account(constraint = collateral_tokens.owner == depositor.key())]
    pub collateral_tokens: Account<'info, TokenAccount>,
    #[account(constraint = arrow.lp_mint == bank.collateral_mint @ ErrorCode::WrongArrow)]
    pub arrow: Account<'info, Arrow>,
}
