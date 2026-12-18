// Clean counterpart of vulnerable/22_auth_optional_admin.rs: same shape, bug fixed.
// The optional admin must sign when present.
use anchor_lang::prelude::*;

pub fn set_fee(ctx: Context<SetFee>, bps: u16) -> Result<()> {
    match &ctx.accounts.admin {
        Some(admin) => require_keys_eq!(admin.key(), ctx.accounts.config.admin),
        None => require!(bps <= 500, ErrorCode::FeeTooHigh),
    }
    ctx.accounts.config.fee_bps = bps;
    Ok(())
}

#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, has_one = manager)]
    pub config: Account<'info, Config>,
    pub manager: Signer<'info>,
    pub admin: Option<Signer<'info>>,
}
