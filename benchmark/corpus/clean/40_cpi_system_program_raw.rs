// Clean counterpart of vulnerable/40_cpi_system_program_raw.rs: same shape, bug fixed.
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

pub fn buy_ticket(ctx: Context<BuyTicket>) -> Result<()> {
    let accounts = Transfer {
        from: ctx.accounts.buyer.to_account_info(),
        to: ctx.accounts.treasury.to_account_info(),
    };
    let cpi = CpiContext::new(ctx.accounts.system_program.to_account_info(), accounts);
    system_program::transfer(cpi, ctx.accounts.raffle.ticket_price)?;
    ctx.accounts.raffle.tickets_sold += 1;
    Ok(())
}

#[derive(Accounts)]
pub struct BuyTicket<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    #[account(mut, has_one = treasury)]
    pub raffle: Account<'info, Raffle>,
    #[account(mut)]
    pub treasury: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}
