// The handler acts in the name of `authority`, but it is a raw account that
// never has to sign: anyone can pass any pubkey.
// Pattern: coral-xyz/sealevel-attacks 0-signer-authorization (repo has no license: rewritten from scratch, no code copied).
use anchor_lang::prelude::*;

#[program]
pub mod signer_authorization {
    use super::*;
    pub fn log_message(ctx: Context<LogMessage>) -> Result<()> {
        msg!("acting as {}", ctx.accounts.authority.key());
        Ok(())
    }
}

#[derive(Accounts)]
pub struct LogMessage<'info> {
    /// CHECK: identity only
    pub authority: AccountInfo<'info>, // ballast-expect: SOL-AUTH-001
}
