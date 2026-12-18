// Clean counterpart of vulnerable/17_wormhole_instructions_sysvar.rs: same shape, bug fixed.
// The account is pinned to the instructions sysvar and read with the checked
// loader, as in the patched bridge.
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{secp256k1_program, sysvar, sysvar::instructions::load_instruction_at_checked};

pub fn verify_signatures(ctx: Context<VerifySignatures>, signer_count: u8) -> Result<()> {
    let secp_ix = load_instruction_at_checked(0, &ctx.accounts.instruction_acc)?;
    require_keys_eq!(secp_ix.program_id, secp256k1_program::ID);
    ctx.accounts.signature_set.verified = signer_count;
    Ok(())
}

#[derive(Accounts)]
pub struct VerifySignatures<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut)]
    pub signature_set: Account<'info, SignatureSet>,
    /// CHECK: pinned to the instructions sysvar
    #[account(address = sysvar::instructions::ID)]
    pub instruction_acc: AccountInfo<'info>,
}
