// The swap is forwarded to `swap_router` with the pool's PDA signature, but the
// program id is never checked. The name does not end in `_program`, so this
// also measures name-based detection honestly.
use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke_signed;

pub fn swap(ctx: Context<Swap>, data: Vec<u8>) -> Result<()> {
    let ix = Instruction {
        program_id: ctx.accounts.swap_router.key(),
        accounts: vec![
            AccountMeta::new(ctx.accounts.pool_vault.key(), false),
            AccountMeta::new_readonly(ctx.accounts.vault_pda.key(), true),
        ],
        data,
    };
    let bump = [ctx.accounts.pool.vault_bump];
    invoke_signed(
        &ix,
        &[
            ctx.accounts.pool_vault.to_account_info(),
            ctx.accounts.vault_pda.to_account_info(),
        ],
        &[&[b"vault", &bump]],
    )?;
    Ok(())
}

#[derive(Accounts)]
pub struct Swap<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub pool_vault: Account<'info, TokenAccount>,
    /// CHECK: PDA that signs the CPI
    #[account(seeds = [b"vault"], bump = pool.vault_bump)]
    pub vault_pda: UncheckedAccount<'info>,
    /// CHECK: forwarded to the CPI
    pub swap_router: AccountInfo<'info>, // ballast-expect: SOL-CPI-004
}
