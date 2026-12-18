// Clean counterpart of vulnerable/35_rem_multisig_signers.rs: same shape, bug fixed.
// Only members that actually signed are counted, each at most once. The
// current rule flags any read of remaining_accounts.
use anchor_lang::prelude::*;
use std::collections::BTreeSet;

pub fn execute(ctx: Context<Execute>) -> Result<()> {
    let multisig = &ctx.accounts.multisig;
    let approvals: BTreeSet<Pubkey> = ctx
        .remaining_accounts
        .iter()
        .filter(|a| a.is_signer && multisig.members.contains(a.key))
        .map(|a| *a.key)
        .collect();
    require!(approvals.len() >= multisig.threshold as usize, ErrorCode::NotEnoughApprovals);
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
