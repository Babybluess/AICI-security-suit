// The escrow is boxed and created on demand; calling `open` on an existing
// escrow resets its maker and amount and strands the deposited tokens.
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
        init_if_needed,
        payer = maker,
        space = 8 + Escrow::LEN,
        seeds = [b"escrow", &seed.to_le_bytes()],
        bump
    )]
    pub escrow: Box<Account<'info, Escrow>>, // ballast-expect: SOL-INIT-007
    pub system_program: Program<'info, System>,
}
