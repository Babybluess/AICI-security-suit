// A router pays out to every account in remaining_accounts without checking
// that they are token accounts owned by the token program.
use anchor_lang::prelude::*;

pub fn distribute(ctx: Context<Distribute>, amount_each: u64) -> Result<()> {
    for acc in ctx.remaining_accounts.iter() { // ballast-expect: SOL-REM-009
        **acc.try_borrow_mut_lamports()? += amount_each;
        **ctx.accounts.treasury.to_account_info().try_borrow_mut_lamports()? -= amount_each;
    }
    Ok(())
}

#[derive(Accounts)]
pub struct Distribute<'info> {
    #[account(mut, has_one = authority)]
    pub treasury: Account<'info, Treasury>,
    pub authority: Signer<'info>,
}
