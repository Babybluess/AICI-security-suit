// Lending borrow reads a price from an account whose owner is never checked.
// An attacker creates an account with a fake price and borrows against it.
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Borrow<'info> {
    #[account(mut, has_one = owner)]
    pub obligation: Account<'info, Obligation>,
    pub owner: Signer<'info>,
    /// CHECK: price is parsed manually in the handler
    pub price_feed: AccountInfo<'info>, // ballast-expect: SOL-OWN-002
    #[account(mut)]
    pub reserve: Account<'info, Reserve>,
}

pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
    let data = ctx.accounts.price_feed.try_borrow_data()?;
    let price = u64::from_le_bytes(data[0..8].try_into().unwrap());
    require!(ctx.accounts.obligation.collateral * price >= amount, ErrorCode::Undercollateralized);
    Ok(())
}
