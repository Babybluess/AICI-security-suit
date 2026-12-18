// Native program: the wallet account is deserialized without checking that
// this program owns it. A fake wallet naming the attacker as authority and the
// real vault as its vault lets them withdraw from the vault.
// Pattern: Neodyme breakpoint workshop level0 (repo has no license: rewritten from scratch, no code copied).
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
    pub vault: Pubkey,
}

pub fn withdraw(_program_id: &Pubkey, accounts: &[AccountInfo], amount: u64) -> ProgramResult {
    let iter = &mut accounts.iter();
    let wallet_info = next_account_info(iter)?;
    let vault_info = next_account_info(iter)?;
    let authority = next_account_info(iter)?;
    let destination = next_account_info(iter)?;
    let wallet = Wallet::try_from_slice(&wallet_info.data.borrow())?; // ballast-expect: SOL-OWN-002
    if !authority.is_signer || wallet.authority != *authority.key || wallet.vault != *vault_info.key {
        return Err(ProgramError::InvalidArgument);
    }
    **vault_info.try_borrow_mut_lamports()? -= amount;
    **destination.try_borrow_mut_lamports()? += amount;
    Ok(())
}
