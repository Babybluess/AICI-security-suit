// An optional admin lifts the fee cap, but `admin` is only compared by key:
// passing the admin's pubkey without its signature skips the cap.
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
    /// CHECK: compared with config.admin in the handler
    pub admin: Option<AccountInfo<'info>>, // ballast-expect: SOL-AUTH-001
}
