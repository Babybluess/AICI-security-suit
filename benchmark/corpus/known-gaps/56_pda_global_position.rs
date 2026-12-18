// Every user's deposit is booked into one global `position` PDA because its
// seeds do not include the user, so any user can withdraw everyone's funds.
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
    #[account(mut, seeds = [b"position"], bump)]
    pub position: Account<'info, Position>, // ballast-expect: SOL-PDA-005
}
