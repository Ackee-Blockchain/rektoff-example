use anchor_lang::prelude::*;

declare_id!("4jxj1E7R8ktMF8D4Qo9o9rceJBHkCSuVy2F1Qx8kEkCd");

pub mod instructions;
pub mod state;

pub use instructions::*;

#[program]
pub mod rektoff_example {

    pub use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        process_initialize(ctx)?;

        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        process_deposit(ctx, amount)?;

        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        process_withdraw(ctx, amount)?;

        Ok(())
    }

    pub fn withdraw_and_close(ctx: Context<WithdrawAndClose>) -> Result<()> {
        process_withdraw_and_close(ctx)?;

        Ok(())
    }
}
