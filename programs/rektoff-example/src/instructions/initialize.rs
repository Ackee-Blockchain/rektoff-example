use anchor_lang::prelude::*;


use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::Mint;
use anchor_spl::token_interface::TokenAccount;
use anchor_spl::token_interface::TokenInterface;

use crate::state::Treasury;

pub fn process_initialize(ctx: Context<Initialize>) -> Result<()> {
    msg!(
        "Initialized treasury for user: {:?}",
        ctx.accounts.user.key()
    );

    ctx.accounts.treasury.authority = ctx.accounts.user.key();
    ctx.accounts.treasury.amount = 0;
    ctx.accounts.treasury.bump = ctx.bumps.treasury;

    Ok(())
}



#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init, 
        payer = user, 
        space = 8 + Treasury::INIT_SPACE, 
        seeds = [b"treasury", user.key().as_ref()], 
        bump
    )]
    pub treasury: Account<'info, Treasury>,

    #[account(
        init,
        payer = user,
        associated_token::mint = mint,
        associated_token::authority = treasury,
        associated_token::token_program = token_program
    )]
    pub treasury_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    // Programs
    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}