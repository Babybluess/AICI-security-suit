// Native program: `User` and `Metadata` have the same layout and no
// discriminator, so a Metadata account (whose `account` field the attacker
// controls) is accepted where a User is expected.
// Pattern: coral-xyz/sealevel-attacks 3-type-cosplay (repo has no license: rewritten from scratch, no code copied).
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

#[derive(BorshSerialize, BorshDeserialize)]
pub struct Metadata {
    pub account: Pubkey,
}

pub fn update_user(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let user_info = next_account_info(iter)?;
    let authority = next_account_info(iter)?;
    if user_info.owner != program_id {
        return Err(ProgramError::IllegalOwner);
    }
    let user = User::try_from_slice(&user_info.data.borrow())?; // ballast-expect: SOL-TYPE-003
    if user.authority != *authority.key || !authority.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    Ok(())
}
