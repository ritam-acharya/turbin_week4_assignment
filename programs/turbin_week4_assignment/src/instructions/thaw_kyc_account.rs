use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    spl_token_2022, thaw_account, ThawAccount, TokenInterface
};
use spl_token_2022::{
    extension::{
        StateWithExtensions,
    },
    state::{Account as TokenAccountState, AccountState},
};
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct ThawKycAccount<'info> {
    /// CHECK: Validated via Token-2022 thaw_account CPI and StateWithExtensions
    #[account(mut, owner = token_program.key())]
    pub token_account: UncheckedAccount<'info>,
    /// CHECK: Validated via Token-2022 thaw_account CPI
    #[account(owner = token_program.key())]
    pub mint: UncheckedAccount<'info>,
    pub freeze_authority: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> ThawKycAccount<'info> {
    pub fn thaw_kyc_account(ctx: Context<ThawKycAccount>) -> Result<()> {
        thaw_account(CpiContext::new(
            ctx.accounts.token_program.key(),
            ThawAccount {
                account: ctx.accounts.token_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                authority: ctx.accounts.freeze_authority.to_account_info(),
            },
        ))?;

        // Verify thawed state via StateWithExtensions
        let acct_info = ctx.accounts.token_account.to_account_info();
        let acct_data = acct_info.try_borrow_data()?;
        let acct_state = StateWithExtensions::<TokenAccountState>::unpack(&acct_data)?;
        require!(
            acct_state.base.state == AccountState::Initialized,
            ErrorCode::AccountStillFrozen
        );

        Ok(())
    }
}