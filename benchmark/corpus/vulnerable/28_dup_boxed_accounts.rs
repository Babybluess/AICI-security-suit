// Boxing changes nothing: `source_vault` and `dest_vault` can be the same
// account, and the rebalance reads both balances before writing.
use anchor_lang::prelude::*;

pub fn rebalance(ctx: Context<Rebalance>, amount: u64) -> Result<()> {
    let source = ctx.accounts.source_vault.balance;
    let dest = ctx.accounts.dest_vault.balance;
    ctx.accounts.source_vault.balance = source - amount;
    ctx.accounts.dest_vault.balance = dest + amount;
    Ok(())
}

#[derive(Accounts)]
pub struct Rebalance<'info> {
    pub admin: Signer<'info>,
    #[account(mut, has_one = admin)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub source_vault: Box<Account<'info, Vault>>,
    #[account(mut)]
    pub dest_vault: Box<Account<'info, Vault>>, // ballast-expect: SOL-DUP-006
}
