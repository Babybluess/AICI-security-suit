// Oracle owner is pinned and sysvars use typed wrappers.
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Borrow<'info> {
    #[account(mut, has_one = owner)]
    pub obligation: Account<'info, Obligation>,
    pub owner: Signer<'info>,
    /// CHECK: owner pinned to the oracle program
    #[account(owner = pyth_receiver::ID)]
    pub price_feed: AccountInfo<'info>,
    pub clock: Sysvar<'info, Clock>,
    /// CHECK: pinned to the instructions sysvar
    #[account(address = sysvar::instructions::ID)]
    pub instructions: AccountInfo<'info>,
    /// CHECK: pinned program id
    #[account(address = oracle_program::ID)]
    pub oracle_program: UncheckedAccount<'info>,
}

pub fn derive(user: Pubkey, program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"reward", user.as_ref()], program_id)
}
