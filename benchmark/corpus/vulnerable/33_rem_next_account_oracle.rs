// The oracle is taken from remaining_accounts and its price is trusted with no
// owner or key check: a fake price makes any obligation liquidatable.
use anchor_lang::prelude::*;
use anchor_lang::solana_program::account_info::next_account_info;

pub fn liquidate(ctx: Context<Liquidate>) -> Result<()> {
    let mut extra = ctx.remaining_accounts.iter(); // ballast-expect: SOL-REM-009
    let oracle = next_account_info(&mut extra)?;
    let price = u64::from_le_bytes(oracle.data.borrow()[0..8].try_into().unwrap());
    let obligation = &mut ctx.accounts.obligation;
    require!(obligation.debt > obligation.collateral * price, ErrorCode::Healthy);
    obligation.liquidated = true;
    Ok(())
}

#[derive(Accounts)]
pub struct Liquidate<'info> {
    pub liquidator: Signer<'info>,
    #[account(mut)]
    pub obligation: Account<'info, Obligation>,
}
