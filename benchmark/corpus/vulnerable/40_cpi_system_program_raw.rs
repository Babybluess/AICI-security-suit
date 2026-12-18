// The ticket price is "paid" through a system_program the caller chooses: a
// fake program returns Ok and the ticket is issued for free.
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};

pub fn buy_ticket(ctx: Context<BuyTicket>) -> Result<()> {
    let price = ctx.accounts.raffle.ticket_price;
    let ix = system_instruction::transfer(ctx.accounts.buyer.key, ctx.accounts.treasury.key, price);
    invoke(
        &ix,
        &[
            ctx.accounts.buyer.to_account_info(),
            ctx.accounts.treasury.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;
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
    /// CHECK: used for the transfer CPI
    pub system_program: AccountInfo<'info>, // ballast-expect: SOL-CPI-004
}
