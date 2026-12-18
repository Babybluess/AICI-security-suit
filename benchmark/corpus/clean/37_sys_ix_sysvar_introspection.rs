// Clean counterpart of vulnerable/37_sys_ix_sysvar_introspection.rs: same shape, bug fixed.
use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar;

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
    /// CHECK: pinned to the instructions sysvar
    #[account(address = sysvar::instructions::ID)]
    pub ix_sysvar: AccountInfo<'info>,
}
