// "Randomness" is read from a slot_hashes account whose address is never
// checked, so the caller chooses the lottery winner.
use anchor_lang::prelude::*;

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
    /// CHECK: read as raw bytes
    pub slot_hashes: UncheckedAccount<'info>, // ballast-expect: SOL-SYS-012
}
