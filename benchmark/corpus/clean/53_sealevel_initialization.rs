// Clean counterpart of known-gaps/53_sealevel_initialization.rs: same shape, bug fixed.
// An `initialized` flag makes the second call fail.
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

#[derive(BorshSerialize, BorshDeserialize)]
pub struct User {
    pub initialized: bool,
    pub authority: Pubkey,
}

pub fn initialize(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let user_info = next_account_info(iter)?;
    let authority = next_account_info(iter)?;
    if user_info.owner != program_id || !authority.is_signer {
        return Err(ProgramError::InvalidArgument);
    }
    if User::try_from_slice(&user_info.data.borrow())?.initialized {
        return Err(ProgramError::AccountAlreadyInitialized);
    }
    let user = User { initialized: true, authority: *authority.key };
    user.serialize(&mut &mut user_info.data.borrow_mut()[..])?;
    Ok(())
}
