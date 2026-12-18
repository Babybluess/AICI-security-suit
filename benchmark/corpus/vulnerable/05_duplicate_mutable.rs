// Passing the same wallet as `from` and `to` doubles the balance because the
// handler writes `to` after reading `from`.
use anchor_lang::prelude::*;

pub fn transfer(ctx: Context<Transfer>, amount: u64) -> Result<()> {
    let from_balance = ctx.accounts.from.balance;
    let to_balance = ctx.accounts.to.balance;
    ctx.accounts.from.balance = from_balance - amount;
    ctx.accounts.to.balance = to_balance + amount;
    Ok(())
}

#[derive(Accounts)]
pub struct Transfer<'info> {
    #[account(mut, has_one = owner)]
    pub from: Account<'info, Wallet>,
    #[account(mut)]
    pub to: Account<'info, Wallet>, // ballast-expect: SOL-DUP-006
    pub owner: Signer<'info>,
}
