// Native program that deserializes account data without checking a type
// discriminator: a `User` account can be passed where `Admin` is expected.
// Step 2 (analyzer MVP) cannot see this (needs data-flow analysis); kept here so the
// benchmark reports the gap honestly. Tracked as SOL-TYPE-003 in ROADMAP.md.
use borsh::BorshDeserialize;
use solana_program::{account_info::AccountInfo, entrypoint::ProgramResult, pubkey::Pubkey};

pub fn process(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let admin_info = &accounts[0];
    if admin_info.owner != program_id {
        return Err(solana_program::program_error::ProgramError::IllegalOwner);
    }
    let admin = Admin::try_from_slice(&admin_info.data.borrow())?; // ballast-expect: SOL-TYPE-003
    let _ = admin;
    Ok(())
}
