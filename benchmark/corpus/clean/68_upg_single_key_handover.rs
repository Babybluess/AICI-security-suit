// Clean counterpart of known-gaps/68_upg_single_key_handover.rs: same shape, bug fixed.
// The new authority must be the governance multisig and must sign
// (`set_upgrade_authority_checked`).
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{bpf_loader_upgradeable, program::invoke};

pub fn handover(ctx: Context<Handover>) -> Result<()> {
    let ix = bpf_loader_upgradeable::set_upgrade_authority_checked(
        &crate::ID,
        ctx.accounts.current_authority.key,
        ctx.accounts.new_authority.key,
    );
    invoke(
        &ix,
        &[
            ctx.accounts.program_data.to_account_info(),
            ctx.accounts.current_authority.to_account_info(),
            ctx.accounts.new_authority.to_account_info(),
        ],
    )?;
    Ok(())
}

#[derive(Accounts)]
pub struct Handover<'info> {
    pub current_authority: Signer<'info>,
    #[account(address = governance::MULTISIG_VAULT)]
    pub new_authority: Signer<'info>,
    /// CHECK: this program's ProgramData account
    #[account(mut, seeds = [crate::ID.as_ref()], bump, seeds::program = bpf_loader_upgradeable::ID)]
    pub program_data: AccountInfo<'info>,
}
