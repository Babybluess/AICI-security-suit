// Clean counterpart of known-gaps/71_neodyme_level4_signed_arbitrary_cpi.rs: same shape, bug fixed.
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
};

pub fn withdraw(program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    let iter = &mut accounts.iter();
    let vault = next_account_info(iter)?;
    let destination = next_account_info(iter)?;
    let vault_authority = next_account_info(iter)?;
    let token_program = next_account_info(iter)?;
    if *token_program.key != spl_token::ID {
        return Err(ProgramError::IncorrectProgramId);
    }
    let (_, bump) = Pubkey::find_program_address(&[b"vault"], program_id);
    let ix = spl_token::instruction::transfer(token_program.key, vault.key, destination.key, vault_authority.key, &[], amount)?;
    invoke_signed(
        &ix,
        &[vault.clone(), destination.clone(), vault_authority.clone(), token_program.clone()],
        &[&[b"vault", &[bump]]],
    )
}
