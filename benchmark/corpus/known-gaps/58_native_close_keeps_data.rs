// Native program: a reward ticket is closed by draining its lamports only.
// Its data and owner are untouched, so a refund in the same transaction
// revives it and the reward is claimed twice.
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
    **ticket.try_borrow_mut_lamports()? = 0; // ballast-expect: SOL-CLOSE-008
    Ok(())
}
