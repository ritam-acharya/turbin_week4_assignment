use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_spl::token_interface::{
    spl_token_2022, TokenInterface
};
use spl_token_2022::{
    extension::{
        confidential_transfer::{instruction as confidential_instruction},
    },
};

#[derive(Accounts)]
pub struct ApproveConfidentialAccount<'info> {
    /// CHECK: Validated via Token-2022 approve_account CPI
    #[account(mut, owner = token_program.key())]
    pub token_account: UncheckedAccount<'info>,
    /// CHECK: Validated via Token-2022 approve_account CPI
    #[account(owner = token_program.key())]
    pub mint: UncheckedAccount<'info>,
    pub authority: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> ApproveConfidentialAccount<'info> {
    pub fn approve_confidential_account(ctx: Context<ApproveConfidentialAccount>) -> Result<()> {
        let ix = confidential_instruction::approve_account(
            &ctx.accounts.token_program.key(),
            &ctx.accounts.token_account.key(),
            &ctx.accounts.mint.key(),
            &ctx.accounts.authority.key(),
            &[],
        )?;
        invoke(
            &ix,
            &[
                ctx.accounts.token_account.to_account_info(),
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.authority.to_account_info(),
                ctx.accounts.token_program.to_account_info(),
            ],
        )?;
        
        Ok(())
    }
}