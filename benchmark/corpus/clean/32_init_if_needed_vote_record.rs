// Clean counterpart of vulnerable/32_init_if_needed_vote_record.rs: same shape, bug fixed.
// `init` makes a second vote by the same voter fail.
use anchor_lang::prelude::*;

pub fn cast_vote(ctx: Context<CastVote>, choice: u8) -> Result<()> {
    let record = &mut ctx.accounts.vote_record;
    record.voter = ctx.accounts.voter.key();
    record.choice = choice;
    ctx.accounts.proposal.tally[choice as usize] += ctx.accounts.voter_weight.amount;
    Ok(())
}

#[derive(Accounts)]
pub struct CastVote<'info> {
    #[account(mut)]
    pub voter: Signer<'info>,
    #[account(mut)]
    pub proposal: Account<'info, Proposal>,
    #[account(has_one = voter)]
    pub voter_weight: Account<'info, VoterWeight>,
    #[account(init, payer = voter, space = 8 + VoteRecord::LEN, seeds = [b"vote", proposal.key().as_ref(), voter.key().as_ref()], bump)]
    pub vote_record: Account<'info, VoteRecord>,
    pub system_program: Program<'info, System>,
}
