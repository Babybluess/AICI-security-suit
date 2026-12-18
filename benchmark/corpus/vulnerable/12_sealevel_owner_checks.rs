// The `owner` field is compared, but the account's program owner is not: a
// forged account that merely looks like a token account is accepted.
// Pattern: coral-xyz/sealevel-attacks 2-owner-checks (repo has no license: rewritten from scratch, no code copied).
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_pack::Pack;
use spl_token::state::Account as SplTokenAccount;

pub fn log_balance(ctx: Context<LogBalance>) -> Result<()> {
    let token = SplTokenAccount::unpack(&ctx.accounts.token.data.borrow())?;
    require_keys_eq!(token.owner, ctx.accounts.authority.key());
    msg!("balance {}", token.amount);
    Ok(())
}

#[derive(Accounts)]
pub struct LogBalance<'info> {
    /// CHECK: unpacked in the handler
    pub token: AccountInfo<'info>, // ballast-expect: SOL-OWN-002
    pub authority: Signer<'info>,
}
