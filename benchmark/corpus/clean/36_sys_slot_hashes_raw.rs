// Clean counterpart of vulnerable/36_sys_slot_hashes_raw.rs: same shape, bug fixed.
// The account is pinned to the SlotHashes sysvar (still not real randomness,
// but no longer attacker-chosen bytes).
use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar;

pub fn draw(ctx: Context<Draw>) -> Result<()> {
    let data = ctx.accounts.slot_hashes.data.borrow();
    let seed = u64::from_le_bytes(data[16..24].try_into().unwrap());
    let lottery = &mut ctx.accounts.lottery;
    lottery.winner = seed % lottery.ticket_count;
    Ok(())
}

#[derive(Accounts)]
pub struct Draw<'info> {
    pub operator: Signer<'info>,
    #[account(mut, has_one = operator)]
    pub lottery: Account<'info, Lottery>,
    /// CHECK: pinned to the SlotHashes sysvar
    #[account(address = sysvar::slot_hashes::ID)]
    pub slot_hashes: UncheckedAccount<'info>,
}
