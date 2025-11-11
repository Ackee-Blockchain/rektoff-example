use anchor_lang::prelude::*;

use anchor_spl::token_2022::transfer_checked;
use anchor_spl::token_2022::TransferChecked;
use anchor_spl::token_interface::Mint;
use anchor_spl::token_interface::TokenAccount;
use anchor_spl::token_interface::TokenInterface;

use crate::state::Treasury;


pub fn process_withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    msg!("Withdrawing {} tokens", amount);

        let treasury = &ctx.accounts.treasury;
        let bump = treasury.bump;

        let amount = if amount > treasury.amount {
            treasury.amount
        } else {
            amount
        };

        if amount > 0 {
            let user_key = ctx.accounts.user.key();

            let signer_seeds: &[&[&[u8]]] = &[&[b"treasury", user_key.as_ref(), &[bump]]];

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

            transfer_checked(transfer_ctx, amount, ctx.accounts.mint.decimals)?;

            let treasury = &mut ctx.accounts.treasury;

            treasury.amount = treasury.amount.checked_sub(amount).unwrap();
        }

        Ok(())
}


#[derive(Accounts)]
pub struct Withdraw<'info> {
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