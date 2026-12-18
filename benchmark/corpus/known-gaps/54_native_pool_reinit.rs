// Native program: `init_pool` overwrites the admin and fee of a pool that
// already holds deposits, so anyone can take over a live pool.
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

#[derive(BorshSerialize, BorshDeserialize)]
pub struct Pool {
    pub admin: Pubkey,
    pub fee_bps: u16,
    pub total_deposits: u64,
}

pub fn init_pool(program_id: &Pubkey, accounts: &[AccountInfo], fee_bps: u16) -> ProgramResult {
    let iter = &mut accounts.iter();
    let pool_info = next_account_info(iter)?;
    let admin = next_account_info(iter)?;
    if pool_info.owner != program_id || !admin.is_signer {
        return Err(ProgramError::InvalidArgument);
    }
    let mut pool = Pool::try_from_slice(&pool_info.data.borrow())?;
    pool.admin = *admin.key; // ballast-expect: SOL-INIT-007
    pool.fee_bps = fee_bps;
    pool.serialize(&mut &mut pool_info.data.borrow_mut()[..])?;
    Ok(())
}
