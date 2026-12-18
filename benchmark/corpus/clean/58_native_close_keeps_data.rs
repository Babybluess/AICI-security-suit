// Clean counterpart of known-gaps/58_native_close_keeps_data.rs: same shape, bug fixed.
// The data is zeroed and the account handed back to the system program.
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

pub fn close_ticket(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let ticket = next_account_info(iter)?;
    let holder = next_account_info(iter)?;
    if ticket.owner != program_id || !holder.is_signer {
        return Err(ProgramError::InvalidArgument);
    }
    **holder.try_borrow_mut_lamports()? += ticket.lamports();
    **ticket.try_borrow_mut_lamports()? = 0;
    ticket.data.borrow_mut().fill(0);
    ticket.assign(&solana_program::system_program::ID);
    ticket.realloc(0, false)?;
    Ok(())
}
