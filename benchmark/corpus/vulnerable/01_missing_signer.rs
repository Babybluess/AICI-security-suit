// Admin can change the fee, but `admin` is never required to sign:
// anyone can pass the real admin's pubkey and set fee = 100%.
use anchor_lang::prelude::*;

#[program]
pub mod fee_config {
    use super::*;
    pub fn set_fee(ctx: Context<SetFee>, bps: u16) -> Result<()> {
        ctx.accounts.config.fee_bps = bps;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, has_one = admin)]
    pub config: Account<'info, Config>,
    /// CHECK: compared through has_one
    pub admin: AccountInfo<'info>, // ballast-expect: SOL-AUTH-001
}

#[account]
pub struct Config {
    pub admin: Pubkey,
    pub fee_bps: u16,
}
