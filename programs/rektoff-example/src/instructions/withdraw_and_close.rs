use anchor_lang::prelude::*;


use anchor_spl::token_2022::close_account;
use anchor_spl::token_2022::CloseAccount;
use anchor_spl::token_interface::Mint;
use anchor_spl::token_interface::TokenAccount;
use anchor_spl::token_interface::TokenInterface;

use anchor_spl::token_2022::transfer_checked;
use anchor_spl::token_2022::TransferChecked;

use crate::state::Treasury;



pub fn process_withdraw_and_close(ctx: Context<WithdrawAndClose>) -> Result<()> {


    msg!(
        "Withdrawing and closing treasury for user: {:?}",
        ctx.accounts.user.key()
    );

    let withdrawable_amount = ctx.accounts.treasury.amount;

    let bump = ctx.accounts.treasury.bump;
    let user_key = ctx.accounts.user.key();
    let signer_seeds: &[&[&[u8]]] = &[&[b"treasury", user_key.as_ref(), &[bump]]];

    if withdrawable_amount > 0 {
        let transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.treasury_token_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.treasury.to_account_info(),
            },
            signer_seeds,
        );

        transfer_checked(
            transfer_ctx,
            withdrawable_amount,
            ctx.accounts.mint.decimals,
        )?;
    }

    let ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        CloseAccount {
            account: ctx.accounts.treasury_token_account.to_account_info(),
            destination: ctx.accounts.user.to_account_info(),
            authority: ctx.accounts.treasury.to_account_info(),
        },
        signer_seeds,
    );

    close_account(ctx)?;

    Ok(())
    
}



#[derive(Accounts)]
pub struct WithdrawAndClose<'info> {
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
        bump,
        close = user
    )]
    pub treasury: Account<'info, Treasury>,

    #[account(
        mut, 
        associated_token::mint = mint, 
        associated_token::authority = treasury,
        associated_token::token_program = token_program,
    )]
    pub treasury_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    // Programs
    pub token_program: Interface<'info, TokenInterface>,
}