// The vote record is created on demand and never checked for a previous vote,
// so the same voter can add their weight to the tally again and again.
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
    #[account(init_if_needed, payer = voter, space = 8 + VoteRecord::LEN, seeds = [b"vote", proposal.key().as_ref(), voter.key().as_ref()], bump)]
    pub vote_record: Account<'info, VoteRecord>, // ballast-expect: SOL-INIT-007
    pub system_program: Program<'info, System>,
}
