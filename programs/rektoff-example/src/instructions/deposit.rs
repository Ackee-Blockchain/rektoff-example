use anchor_lang::prelude::*;

use anchor_spl::token_2022::transfer_checked;
use anchor_spl::token_2022::TransferChecked;
use anchor_spl::token_interface::Mint;
use anchor_spl::token_interface::TokenAccount;
use anchor_spl::token_interface::TokenInterface;

use crate::state::Treasury;

pub fn process_deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    msg!("Depositing {} tokens", amount);

        let transfer_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.user_token_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.treasury_token_account.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        );

        transfer_checked(transfer_ctx, amount, ctx.accounts.mint.decimals)?;

        let treasury = &mut ctx.accounts.treasury;

        treasury.amount = treasury.amount.checked_add(amount).unwrap();
        Ok(())
}


#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut, 
        associated_token::mint = mint, 
        associated_token::authority = user,
        associated_token::token_program = token_program
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut, 
        seeds = [b"treasury", user.key().as_ref()], 
        bump
    )]
    pub treasury: Account<'info, Treasury>,
    #[account(
        mut, 
        associated_token::mint = mint, 
        associated_token::authority = treasury,
        associated_token::token_program = token_program
    )]
    pub treasury_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    // Programs
    pub token_program: Interface<'info, TokenInterface>,
}