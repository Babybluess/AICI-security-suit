// Clean counterpart of known-gaps/51_type_confusion_length_only.rs: same shape, bug fixed.
// An 8-byte discriminator and an exact length identify the config account.
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

pub const CONFIG_TAG: [u8; 8] = *b"CONFIG01";

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Config {
    pub tag: [u8; 8],
    pub admin: Pubkey,
    pub fee_bps: u64,
}

pub fn set_fee(program_id: &Pubkey, accounts: &[AccountInfo], fee_bps: u64) -> ProgramResult {
    let iter = &mut accounts.iter();
    let config_info = next_account_info(iter)?;
    let admin = next_account_info(iter)?;
    if config_info.owner != program_id || config_info.data_len() != core::mem::size_of::<Config>() {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut data = config_info.data.borrow_mut();
    let config: &mut Config = bytemuck::from_bytes_mut(&mut data[..]);
    if config.tag != CONFIG_TAG {
        return Err(ProgramError::InvalidAccountData);
    }
    if !admin.is_signer || config.admin != *admin.key {
        return Err(ProgramError::MissingRequiredSignature);
    }
    config.fee_bps = fee_bps;
    Ok(())
}
