// Clean counterpart of vulnerable/11_sealevel_account_data_matching.rs: same shape, bug fixed.
// A typed token account (owner program checked by Anchor) whose `owner` field
// must be the signer.
use anchor_lang::prelude::*;

pub fn claim_airdrop(ctx: Context<ClaimAirdrop>) -> Result<()> {
    ctx.accounts.claim.amount = ctx.accounts.token.amount / 10;
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimAirdrop<'info> {
    #[account(constraint = token.owner == authority.key() @ ErrorCode::WrongOwner)]
    pub token: Account<'info, TokenAccount>,
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(init, payer = authority, space = 8 + 8, seeds = [b"claim", authority.key().as_ref()], bump)]
    pub claim: Account<'info, Claim>,
    pub system_program: Program<'info, System>,
}
