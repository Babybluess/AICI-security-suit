// A token account is unpacked by hand: neither its program owner nor its
// `owner` field is checked, so the caller can claim against anyone's balance.
// Pattern: coral-xyz/sealevel-attacks 1-account-data-matching (repo has no license: rewritten from scratch, no code copied).
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_pack::Pack;
use spl_token::state::Account as SplTokenAccount;

pub fn claim_airdrop(ctx: Context<ClaimAirdrop>) -> Result<()> {
    let token = SplTokenAccount::unpack(&ctx.accounts.token.data.borrow())?;
    ctx.accounts.claim.amount = token.amount / 10;
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimAirdrop<'info> {
    /// CHECK: unpacked in the handler
    pub token: AccountInfo<'info>, // ballast-expect: SOL-OWN-002
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(init, payer = authority, space = 8 + 8, seeds = [b"claim", authority.key().as_ref()], bump)]
    pub claim: Account<'info, Claim>,
    pub system_program: Program<'info, System>,
}
