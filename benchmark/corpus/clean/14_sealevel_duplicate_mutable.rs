// Clean counterpart of vulnerable/14_sealevel_duplicate_mutable.rs: same shape, bug fixed.
// The two accounts must differ.
use anchor_lang::prelude::*;

pub fn update(ctx: Context<Update>, a: u64, b: u64) -> Result<()> {
    ctx.accounts.user_a.data = a;
    ctx.accounts.user_b.data = b;
    Ok(())
}

#[derive(Accounts)]
pub struct Update<'info> {
    #[account(mut)]
    pub user_a: Account<'info, User>,
    #[account(mut, constraint = user_a.key() != user_b.key() @ ErrorCode::SameAccount)]
    pub user_b: Account<'info, User>,
}
