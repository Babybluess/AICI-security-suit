// Clean counterpart of vulnerable/38_own_zero_copy_cast.rs: same shape, bug fixed.
// The LP state must be owned by the AMM program.
use anchor_lang::prelude::*;

pub fn value_collateral(ctx: Context<ValueCollateral>) -> Result<()> {
    let data = ctx.accounts.lp_state.data.borrow();
    let state: &LpState = bytemuck::from_bytes(&data[8..8 + core::mem::size_of::<LpState>()]);
    ctx.accounts.obligation.collateral_value = state.virtual_price * ctx.accounts.obligation.lp_amount;
    Ok(())
}

#[derive(Accounts)]
pub struct ValueCollateral<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner)]
    pub obligation: Account<'info, Obligation>,
    /// CHECK: owned by the AMM program, cast with bytemuck in the handler
    #[account(owner = amm::ID)]
    pub lp_state: AccountInfo<'info>,
}
