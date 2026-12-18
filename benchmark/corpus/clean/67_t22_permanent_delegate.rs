// Clean counterpart of known-gaps/67_t22_permanent_delegate.rs: same shape, bug fixed.
// Mints with dangerous extensions are refused.
use anchor_lang::prelude::*;
use anchor_spl::token_2022::spl_token_2022::extension::{BaseStateWithExtensions, ExtensionType, StateWithExtensions};
use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
use anchor_spl::token_interface::Mint;

const FORBIDDEN: &[ExtensionType] = &[
    ExtensionType::PermanentDelegate,
    ExtensionType::TransferHook,
    ExtensionType::TransferFeeConfig,
];

pub fn create_market(ctx: Context<CreateMarket>) -> Result<()> {
    let info = ctx.accounts.mint.to_account_info();
    let data = info.data.borrow();
    let mint = StateWithExtensions::<MintState>::unpack(&data)?;
    let extensions = mint.get_extension_types()?;
    require!(!extensions.iter().any(|e| FORBIDDEN.contains(e)), ErrorCode::UnsupportedMint);
    ctx.accounts.market.collateral_mint = ctx.accounts.mint.key();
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
