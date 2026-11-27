use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    spl_token_2022,
    transfer_checked, TokenInterface,
    TransferChecked
};
use spl_token_2022::{
    extension::{
        StateWithExtensions,
    },
    state::{Mint as MintState},
};

#[derive(Accounts)]
pub struct ExecuteDelegatedTransfer<'info> {
    /// CHECK: Validated via Token-2022 transfer_checked CPI
    #[account(mut, owner = token_program.key())]
    pub source: UncheckedAccount<'info>,
    /// CHECK: Unpacked via StateWithExtensions in handler
    #[account(owner = token_program.key())]
    pub mint: UncheckedAccount<'info>,
    /// CHECK: Validated via Token-2022 transfer_checked CPI
    #[account(mut, owner = token_program.key())]
    pub destination: UncheckedAccount<'info>,
    pub delegate: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> ExecuteDelegatedTransfer<'info> {
    pub fn execute_delegated_transfer(
        ctx: Context<ExecuteDelegatedTransfer>,
        amount: u64,
    ) -> Result<()> {
        let mint_info = ctx.accounts.mint.to_account_info();
        let mint_data = mint_info.try_borrow_data()?;
        let mint_state = StateWithExtensions::<MintState>::unpack(&mint_data)?;
        let decimals = mint_state.base.decimals;
        drop(mint_data);

        transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.source.to_account_info(),
                    mint: mint_info,
                    to: ctx.accounts.destination.to_account_info(),
                    authority: ctx.accounts.delegate.to_account_info(),
                },
            ),
            amount,
            decimals,
        )?;
        Ok(())
    }
}