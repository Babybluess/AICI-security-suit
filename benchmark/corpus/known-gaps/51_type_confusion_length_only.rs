// Native program: the config is cast from any program-owned account whose
// data is long enough. A larger Pool account passes the length check, and its
// first 32 bytes (the pool creator) are read as the config admin.
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Config {
    pub admin: Pubkey,
    pub fee_bps: u64,
}

pub fn set_fee(program_id: &Pubkey, accounts: &[AccountInfo], fee_bps: u64) -> ProgramResult {
    let iter = &mut accounts.iter();
    let config_info = next_account_info(iter)?;
    let admin = next_account_info(iter)?;
    if config_info.owner != program_id || config_info.data_len() < core::mem::size_of::<Config>() {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut data = config_info.data.borrow_mut();
    let config: &mut Config = bytemuck::from_bytes_mut(&mut data[..core::mem::size_of::<Config>()]); // ballast-expect: SOL-TYPE-003
    if !admin.is_signer || config.admin != *admin.key {
        return Err(ProgramError::MissingRequiredSignature);
    }
    config.fee_bps = fee_bps;
    Ok(())
}
