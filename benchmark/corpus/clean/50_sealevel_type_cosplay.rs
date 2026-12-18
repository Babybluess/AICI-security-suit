// Clean counterpart of known-gaps/50_sealevel_type_cosplay.rs: same shape, bug fixed.
// Every account starts with a kind tag that is checked before use.
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

#[derive(BorshSerialize, BorshDeserialize, PartialEq)]
pub enum AccountKind {
    User,
    Metadata,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct User {
    pub kind: AccountKind,
    pub authority: Pubkey,
}

pub fn update_user(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let user_info = next_account_info(iter)?;
    let authority = next_account_info(iter)?;
    if user_info.owner != program_id {
        return Err(ProgramError::IllegalOwner);
    }
    let user = User::try_from_slice(&user_info.data.borrow())?;
    if user.kind != AccountKind::User {
        return Err(ProgramError::InvalidAccountData);
    }
    if user.authority != *authority.key || !authority.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    Ok(())
}
