// Clean counterpart of vulnerable/41_dup_internal_ledger.rs: same shape, bug fixed.
use anchor_lang::prelude::*;

pub fn swap(ctx: Context<Swap>, amount_in: u64) -> Result<()> {
    let amount_out = amount_in * ctx.accounts.market.rate / 1_000_000;
    let input = ctx.accounts.user_in.amount;
    let output = ctx.accounts.user_out.amount;
    ctx.accounts.user_in.amount = input - amount_in;
    ctx.accounts.user_out.amount = output + amount_out;
    Ok(())
}

#[derive(Accounts)]
pub struct Swap<'info> {
    pub user: Signer<'info>,
    pub market: Account<'info, Market>,
    #[account(mut, has_one = user)]
    pub user_in: Account<'info, Balance>,
    #[account(mut, has_one = user, constraint = user_out.key() != user_in.key() @ ErrorCode::SameBalance)]
    pub user_out: Account<'info, Balance>,
}
