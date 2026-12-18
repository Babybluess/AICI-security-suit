// Native program: the authority's key is compared but `is_signer` is never
// checked, so anyone can withdraw by naming the real authority.
// Pattern: Neodyme breakpoint workshop level1 (repo has no license: rewritten from scratch, no code copied).
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

#[derive(BorshSerialize, BorshDeserialize)]
pub struct Wallet {
    pub authority: Pubkey,
}

pub fn withdraw(program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    let iter = &mut accounts.iter();
    let wallet_info = next_account_info(iter)?;
    let authority = next_account_info(iter)?;
    let destination = next_account_info(iter)?;
    if wallet_info.owner != program_id {
        return Err(ProgramError::IllegalOwner);
    }
    let wallet = Wallet::try_from_slice(&wallet_info.data.borrow())?;
    if wallet.authority != *authority.key { // ballast-expect: SOL-AUTH-001
        return Err(ProgramError::InvalidArgument);
    }
    **wallet_info.try_borrow_mut_lamports()? -= amount;
    **destination.try_borrow_mut_lamports()? += amount;
    Ok(())
}
