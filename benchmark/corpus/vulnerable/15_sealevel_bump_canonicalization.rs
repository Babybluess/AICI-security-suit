// The bump comes from instruction data, so the caller can pick any valid
// bump and point the handler at a PDA other than the canonical one.
// Pattern: coral-xyz/sealevel-attacks 7-bump-seed-canonicalization (repo has no license: rewritten from scratch, no code copied).
use anchor_lang::prelude::*;

pub fn set_value(ctx: Context<SetValue>, key: u64, value: u64, bump: u8) -> Result<()> {
    let seeds: &[&[u8]] = &[&key.to_le_bytes(), &[bump]];
    let address = Pubkey::create_program_address(seeds, ctx.program_id) // ballast-expect: SOL-PDA-005
        .map_err(|_| error!(ErrorCode::InvalidSeeds))?;
    require_keys_eq!(address, ctx.accounts.data.key());
    ctx.accounts.data.value = value;
    Ok(())
}

#[derive(Accounts)]
pub struct SetValue<'info> {
    #[account(mut)]
    pub data: Account<'info, Data>,
}
