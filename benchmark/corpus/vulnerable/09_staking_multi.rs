// A staking program with several issues in one instruction set.
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Unstake<'info> {
    #[account(mut, has_one = pool_admin)]
    pub pool: Account<'info, Pool>,
    /// CHECK: checked against pool.pool_admin
    pub pool_admin: UncheckedAccount<'info>, // ballast-expect: SOL-AUTH-001
    #[account(mut)]
    pub stake_a: Account<'info, StakeEntry>,
    #[account(mut)]
    pub stake_b: Account<'info, StakeEntry>, // ballast-expect: SOL-DUP-006
    /// CHECK: rewards mint config, parsed manually
    pub reward_config: AccountInfo<'info>, // ballast-expect: SOL-OWN-002
    /// CHECK: clock sysvar
    pub clock: AccountInfo<'info>, // ballast-expect: SOL-SYS-012
    /// CHECK: cpi target
    pub cpi_program: AccountInfo<'info>, // ballast-expect: SOL-CPI-004
}
