// Native program, release build: withdrawing more than the stored balance
// wraps it to a huge number instead of failing.
// Pattern: Neodyme breakpoint workshop level2 (repo has no license: rewritten from scratch, no code copied).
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
    pub balance: u64,
}

pub fn withdraw(program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    let iter = &mut accounts.iter();
    let wallet_info = next_account_info(iter)?;
    let authority = next_account_info(iter)?;
    if wallet_info.owner != program_id {
        return Err(ProgramError::IllegalOwner);
    }
    let mut wallet = Wallet::try_from_slice(&wallet_info.data.borrow())?;
    if !authority.is_signer || wallet.authority != *authority.key {
        return Err(ProgramError::MissingRequiredSignature);
    }
    wallet.balance -= amount; // ballast-expect: SOL-ARITH-001
    wallet.serialize(&mut &mut wallet_info.data.borrow_mut()[..])?;
    Ok(())
}
