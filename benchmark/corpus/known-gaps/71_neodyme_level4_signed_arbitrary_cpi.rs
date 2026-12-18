// Native program: the vault PDA signs a "token transfer" sent to whatever
// token program the caller passes. A malicious program receives the PDA's
// signature and can use it for anything.
// Pattern: Neodyme breakpoint workshop level4 (repo has no license: rewritten from scratch, no code copied).
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    pubkey::Pubkey,
};

pub fn withdraw(program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    let iter = &mut accounts.iter();
    let vault = next_account_info(iter)?;
    let destination = next_account_info(iter)?;
    let vault_authority = next_account_info(iter)?;
    let token_program = next_account_info(iter)?;
    let (_, bump) = Pubkey::find_program_address(&[b"vault"], program_id);
    let ix = spl_token::instruction::transfer(token_program.key, vault.key, destination.key, vault_authority.key, &[], amount)?; // ballast-expect: SOL-CPI-004
    invoke_signed(
        &ix,
        &[vault.clone(), destination.clone(), vault_authority.clone(), token_program.clone()],
        &[&[b"vault", &[bump]]],
    )
}
