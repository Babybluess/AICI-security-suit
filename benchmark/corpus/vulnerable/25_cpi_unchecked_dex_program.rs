// Orders are forwarded to `dex_program` without checking its id, so a fake
// "DEX" reports fills that never happened.
use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke;

pub fn place_order(ctx: Context<PlaceOrder>, data: Vec<u8>) -> Result<()> {
    let ix = Instruction {
        program_id: ctx.accounts.dex_program.key(),
        accounts: vec![AccountMeta::new(ctx.accounts.user_account.key(), false)],
        data,
    };
    invoke(&ix, &[ctx.accounts.user_account.to_account_info()])?;
    ctx.accounts.user_account.open_orders += 1;
    Ok(())
}

#[derive(Accounts)]
pub struct PlaceOrder<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner)]
    pub user_account: Account<'info, UserAccount>,
    /// CHECK: forwarded to the CPI
    pub dex_program: UncheckedAccount<'info>, // ballast-expect: SOL-CPI-004
}
