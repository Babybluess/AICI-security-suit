// Native program: `initialize` never checks whether the account was already
// set up, so anyone can call it again and make themselves the authority.
// Pattern: coral-xyz/sealevel-attacks 4-initialization (repo has no license: rewritten from scratch, no code copied).
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

#[derive(BorshSerialize, BorshDeserialize)]
pub struct User {
    pub authority: Pubkey,
}

pub fn initialize(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let user_info = next_account_info(iter)?;
    let authority = next_account_info(iter)?;
    if user_info.owner != program_id || !authority.is_signer {
        return Err(ProgramError::InvalidArgument);
    }
    let user = User { authority: *authority.key };
    user.serialize(&mut &mut user_info.data.borrow_mut()[..])?; // ballast-expect: SOL-INIT-007
    Ok(())
}
