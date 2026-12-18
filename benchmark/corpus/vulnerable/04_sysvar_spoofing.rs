// Signature verification reads the instructions sysvar from an account whose
// address is never checked (same class of bug as the 2022 Wormhole exploit).
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct VerifySignatures<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut)]
    pub signature_set: Account<'info, SignatureSet>,
    /// CHECK: read with load_instruction_at
    pub instruction_acc: AccountInfo<'info>, // ballast-expect: SOL-OWN-002
    /// CHECK: sysvar
    pub instructions: AccountInfo<'info>, // ballast-expect: SOL-SYS-012
}
