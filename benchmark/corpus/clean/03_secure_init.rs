// Separate init, distinct PDAs that cannot alias, and a typed admin.
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct InitPosition<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(init, payer = payer, space = 8 + Position::LEN, seeds = [b"position", payer.key().as_ref()], bump)]
    pub position: Account<'info, Position>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Rebalance<'info> {
    pub admin: Signer<'info>,
    #[account(mut, seeds = [b"bucket", b"a"], bump)]
    pub bucket_a: Account<'info, Bucket>,
    #[account(mut, seeds = [b"bucket", b"b"], bump)]
    pub bucket_b: Account<'info, Bucket>,
    #[account(mut, has_one = admin)]
    pub config: Account<'info, Config>,
}
