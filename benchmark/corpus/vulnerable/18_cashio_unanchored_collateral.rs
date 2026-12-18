// Reduced reproduction of the Cashio exploit (March 2022). Collateral is
// checked only against `arrow`, and `arrow` (which names the accepted LP mint)
// is never tied to the bank or owner-checked. A chain of fake accounts let the
// attacker mint unbacked CASH against worthless tokens.
// Sources: Halborn and CertiK incident analyses. Rewritten, no code copied.
use anchor_lang::prelude::*;

pub fn print_cash(ctx: Context<PrintCash>, amount: u64) -> Result<()> {
    let arrow = Arrow::try_deserialize(&mut &ctx.accounts.arrow.data.borrow()[..])?;
    require_keys_eq!(ctx.accounts.collateral_tokens.mint, arrow.lp_mint);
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
    /// CHECK: deserialized in the handler
    pub arrow: AccountInfo<'info>, // ballast-expect: SOL-OWN-002
}
