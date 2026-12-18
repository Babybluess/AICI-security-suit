// Clean counterpart of vulnerable/12_sealevel_owner_checks.rs: same shape, bug fixed.
// The raw account stays, but Anchor checks that the token program owns it.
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
    /// CHECK: owned by the token program, unpacked in the handler
    #[account(owner = spl_token::ID)]
    pub token: AccountInfo<'info>,
    pub authority: Signer<'info>,
}
