// Any Token-2022 mint is accepted as collateral. A mint with a permanent
// delegate lets its creator pull the collateral out of the vault at will.
use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;

pub fn create_market(ctx: Context<CreateMarket>) -> Result<()> {
    ctx.accounts.market.collateral_mint = ctx.accounts.mint.key(); // ballast-expect: SOL-T22-011
    Ok(())
}

#[derive(Accounts)]
pub struct CreateMarket<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(init, payer = creator, space = 8 + Market::LEN, seeds = [b"market", mint.key().as_ref()], bump)]
    pub market: Account<'info, Market>,
    pub system_program: Program<'info, System>,
}
