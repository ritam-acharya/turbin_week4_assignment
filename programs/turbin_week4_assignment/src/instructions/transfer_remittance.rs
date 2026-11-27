use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    spl_token_2022,
    transfer_checked_with_fee, TokenInterface, TransferCheckedWithFee
};
use spl_token_2022::{
    extension::{
        transfer_fee::TransferFeeConfig, BaseStateWithExtensions,
        StateWithExtensions,
    },
    state::{Mint as MintState},
};
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct TransferRemittance<'info> {
    /// CHECK: Validated via Token-2022 transfer_checked_with_fee CPI
    #[account(mut, owner = token_program.key())]
    pub source: UncheckedAccount<'info>,
    /// CHECK: Unpacked via StateWithExtensions in handler
    #[account(owner = token_program.key())]
    pub mint: UncheckedAccount<'info>,
    /// CHECK: Validated via Token-2022 transfer_checked_with_fee CPI
    #[account(mut, owner = token_program.key())]
    pub destination: UncheckedAccount<'info>,
    pub authority: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> TransferRemittance<'info> {
    pub fn transfer_remittance(ctx: Context<TransferRemittance>, amount: u64) -> Result<()> {
        let mint_info = ctx.accounts.mint.to_account_info();
        let mint_data = mint_info.try_borrow_data()?;
        let mint_state = StateWithExtensions::<MintState>::unpack(&mint_data)?;

        let decimals = mint_state.base.decimals;
        let fee_config = mint_state.get_extension::<TransferFeeConfig>()?;
        let current_epoch = Clock::get()?.epoch;
        let expected_fee = fee_config
            .calculate_epoch_fee(current_epoch, amount)
            .ok_or(ErrorCode::FeeCalculationOverflow)?;
        drop(mint_data);

        transfer_checked_with_fee(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                TransferCheckedWithFee {
                    token_program_id: ctx.accounts.token_program.to_account_info(),
                    source: ctx.accounts.source.to_account_info(),
                    mint: mint_info,
                    destination: ctx.accounts.destination.to_account_info(),
                    authority: ctx.accounts.authority.to_account_info(),
                },
            ),
            amount,
            decimals,
            expected_fee,
        )?;
        
        Ok(())
    }
}