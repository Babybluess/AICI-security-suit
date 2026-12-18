// Clean counterpart of known-gaps/52_neodyme_level3_type_confusion.rs: same shape, bug fixed.
// Accounts are stored as a tagged enum, so a Vault cannot be read as a TipPool.
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

#[derive(BorshSerialize, BorshDeserialize)]
pub enum State {
    Vault { creator: Pubkey, value: u64 },
    TipPool { withdraw_authority: Pubkey, value: u64 },
}

pub fn withdraw(program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    let iter = &mut accounts.iter();
    let pool_info = next_account_info(iter)?;
    let authority = next_account_info(iter)?;
    if pool_info.owner != program_id {
        return Err(ProgramError::IllegalOwner);
    }
    let State::TipPool { withdraw_authority, value } = State::try_from_slice(&pool_info.data.borrow())? else {
        return Err(ProgramError::InvalidAccountData);
    };
    if !authority.is_signer || withdraw_authority != *authority.key || value < amount {
        return Err(ProgramError::InvalidArgument);
    }
    let updated = State::TipPool { withdraw_authority, value: value - amount };
    updated.serialize(&mut &mut pool_info.data.borrow_mut()[..])?;
    Ok(())
}
