// Reduced reproduction of the Wormhole bridge exploit (February 2022). The
// signature check reads the secp256k1 instruction through `instruction_acc`
// without comparing its address with the instructions sysvar, so a fake
// "sysvar" holding a pre-made instruction marks forged signatures as valid.
// The field name hides the sysvar role from name-based detection.
// Sources: Kudelski Security and CertiK post-mortems. Rewritten, no code copied.
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{secp256k1_program, sysvar::instructions::load_instruction_at};

pub fn verify_signatures(ctx: Context<VerifySignatures>, signer_count: u8) -> Result<()> {
    // The deprecated `load_instruction_at` trusts whatever bytes it is given.
    let secp_ix = load_instruction_at(0, &ctx.accounts.instruction_acc.data.borrow())
        .map_err(|_| error!(ErrorCode::BadInstruction))?;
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
    /// CHECK: expected to be the instructions sysvar
    pub instruction_acc: AccountInfo<'info>, // ballast-expect: SOL-SYS-012, SOL-OWN-002
}
