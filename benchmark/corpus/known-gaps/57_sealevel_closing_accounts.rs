// The account is "closed" by moving its lamports out, but its data stays. A
// later instruction in the same transaction refunds rent and the account is
// revived with its old state.
// Pattern: coral-xyz/sealevel-attacks 9-closing-accounts (repo has no license: rewritten from scratch, no code copied).
use anchor_lang::prelude::*;

pub fn close(ctx: Context<Close>) -> Result<()> {
    let account = ctx.accounts.account.to_account_info();
    let destination = ctx.accounts.destination.to_account_info();
    **destination.try_borrow_mut_lamports()? += account.lamports();
    **account.try_borrow_mut_lamports()? = 0; // ballast-expect: SOL-CLOSE-008
    Ok(())
}

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(mut, has_one = destination)]
    pub account: Account<'info, Data>,
    #[account(mut)]
    pub destination: Signer<'info>,
}
