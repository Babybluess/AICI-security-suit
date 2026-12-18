// LP state is cast from raw bytes with bytemuck; nothing checks which program
// owns the account, so a forged state inflates the collateral value.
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
    /// CHECK: cast with bytemuck in the handler
    pub lp_state: AccountInfo<'info>, // ballast-expect: SOL-OWN-002
}
