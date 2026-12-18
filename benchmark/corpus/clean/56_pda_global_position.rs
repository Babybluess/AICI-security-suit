// Clean counterpart of known-gaps/56_pda_global_position.rs: same shape, bug fixed.
// The position PDA is per user.
use anchor_lang::prelude::*;

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let position = &mut ctx.accounts.position;
    require!(position.amount >= amount, ErrorCode::Insufficient);
    position.amount -= amount;
    **position.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.user.try_borrow_mut_lamports()? += amount;
    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut, seeds = [b"position", user.key().as_ref()], bump)]
    pub position: Account<'info, Position>,
}
