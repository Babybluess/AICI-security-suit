// Approvals are counted from remaining_accounts by key only: a member's pubkey
// can be passed without that member signing.
use anchor_lang::prelude::*;

pub fn execute(ctx: Context<Execute>) -> Result<()> {
    let multisig = &ctx.accounts.multisig;
    let approvals = ctx
        .remaining_accounts // ballast-expect: SOL-REM-009
        .iter()
        .filter(|a| multisig.members.contains(a.key))
        .count();
    require!(approvals >= multisig.threshold as usize, ErrorCode::NotEnoughApprovals);
    ctx.accounts.transaction.executed = true;
    Ok(())
}

#[derive(Accounts)]
pub struct Execute<'info> {
    pub proposer: Signer<'info>,
    pub multisig: Account<'info, Multisig>,
    #[account(mut, has_one = multisig)]
    pub transaction: Account<'info, Transaction>,
}
