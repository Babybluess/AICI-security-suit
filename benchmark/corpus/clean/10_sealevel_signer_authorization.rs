// Clean counterpart of vulnerable/10_sealevel_signer_authorization.rs: same shape, bug fixed.
// `authority` must sign.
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
    pub authority: Signer<'info>,
}
