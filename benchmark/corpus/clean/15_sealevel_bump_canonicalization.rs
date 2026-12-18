// Clean counterpart of vulnerable/15_sealevel_bump_canonicalization.rs: same shape, bug fixed.
// The canonical bump is derived, and a different one is rejected.
use anchor_lang::prelude::*;

pub fn set_value(ctx: Context<SetValue>, key: u64, value: u64, bump: u8) -> Result<()> {
    let (address, canonical) = Pubkey::find_program_address(&[&key.to_le_bytes()], ctx.program_id);
    require_eq!(bump, canonical, ErrorCode::InvalidSeeds);
    require_keys_eq!(address, ctx.accounts.data.key());
    ctx.accounts.data.value = value;
    Ok(())
}

#[derive(Accounts)]
pub struct SetValue<'info> {
    #[account(mut)]
    pub data: Account<'info, Data>,
}
