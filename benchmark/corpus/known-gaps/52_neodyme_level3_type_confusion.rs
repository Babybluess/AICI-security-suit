// Native program: withdrawals read a `TipPool` from an account that could just
// as well be a `Vault`; the vault's large `value` field is read as the pool's
// balance and paid out.
// Pattern: Neodyme breakpoint workshop level3 (repo has no license: rewritten from scratch, no code copied).
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

#[derive(BorshSerialize, BorshDeserialize)]
pub struct Vault {
    pub creator: Pubkey,
    pub value: u64,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct TipPool {
    pub withdraw_authority: Pubkey,
    pub value: u64,
}

pub fn withdraw(program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    let iter = &mut accounts.iter();
    let pool_info = next_account_info(iter)?;
    let authority = next_account_info(iter)?;
    if pool_info.owner != program_id {
        return Err(ProgramError::IllegalOwner);
    }
    let mut pool = TipPool::try_from_slice(&pool_info.data.borrow())?; // ballast-expect: SOL-TYPE-003
    if !authority.is_signer || pool.withdraw_authority != *authority.key || pool.value < amount {
        return Err(ProgramError::InvalidArgument);
    }
    pool.value -= amount;
    pool.serialize(&mut &mut pool_info.data.borrow_mut()[..])?;
    Ok(())
}
