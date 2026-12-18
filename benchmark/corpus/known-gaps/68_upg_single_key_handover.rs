// The upgrade authority is handed to any key a single signer names, without
// the new key signing and without a multisig or timelock: one compromised key
// (or one typo) controls every future upgrade.
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{bpf_loader_upgradeable, program::invoke};

pub fn handover(ctx: Context<Handover>) -> Result<()> {
    let ix = bpf_loader_upgradeable::set_upgrade_authority( // ballast-expect: SOL-UPG-013
        &crate::ID,
        ctx.accounts.current_authority.key,
        Some(ctx.accounts.new_authority.key),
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
    /// CHECK: any key
    pub new_authority: UncheckedAccount<'info>, // ballast-expect: SOL-AUTH-001
    /// CHECK: this program's ProgramData account
    #[account(mut, seeds = [crate::ID.as_ref()], bump, seeds::program = bpf_loader_upgradeable::ID)]
    pub program_data: AccountInfo<'info>,
}
