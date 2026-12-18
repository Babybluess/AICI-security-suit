// Clean counterpart of vulnerable/31_init_if_needed_boxed_escrow.rs: same shape, bug fixed.
use anchor_lang::prelude::*;

pub fn open(ctx: Context<Open>, seed: u64, amount: u64) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    escrow.maker = ctx.accounts.maker.key();
    escrow.seed = seed;
    escrow.amount = amount;
    Ok(())
}

#[derive(Accounts)]
#[instruction(seed: u64)]
pub struct Open<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,
    #[account(
        init,
        payer = maker,
        space = 8 + Escrow::LEN,
        seeds = [b"escrow", &seed.to_le_bytes()],
        bump
    )]
    pub escrow: Box<Account<'info, Escrow>>,
    pub system_program: Program<'info, System>,
}
