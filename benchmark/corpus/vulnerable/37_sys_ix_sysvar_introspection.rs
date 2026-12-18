// A flash loan checks that a repay instruction follows by parsing
// `ix_sysvar` by hand, but the account is never pinned to the instructions
// sysvar: a fake account claims the repayment exists.
use anchor_lang::prelude::*;

pub fn flash_borrow(ctx: Context<FlashBorrow>, amount: u64) -> Result<()> {
    let data = ctx.accounts.ix_sysvar.data.borrow();
    require!(contains_repay(&data, ctx.program_id, amount), ErrorCode::NoRepay);
    ctx.accounts.reserve.borrowed += amount;
    Ok(())
}

#[derive(Accounts)]
pub struct FlashBorrow<'info> {
    pub borrower: Signer<'info>,
    #[account(mut)]
    pub reserve: Account<'info, Reserve>,
    /// CHECK: parsed by contains_repay
    pub ix_sysvar: AccountInfo<'info>, // ballast-expect: SOL-SYS-012
}
