use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_spl::token_interface::{
    default_account_state_initialize, initialize_mint2, metadata_pointer_initialize,
    mint_close_authority_initialize, permanent_delegate_initialize, spl_token_2022,
    transfer_fee_initialize,
    DefaultAccountStateInitialize, InitializeMint2, MetadataPointerInitialize,
    MintCloseAuthorityInitialize, PermanentDelegateInitialize, TokenInterface, TransferFeeInitialize,
};
use spl_token_2022::{
    extension::{
        confidential_transfer::{instruction as confidential_instruction},
        confidential_transfer_fee::instruction as confidential_fee_instruction,
        ExtensionType
    },
    state::{AccountState, Mint as MintState},
};

#[derive(Accounts)]
pub struct CreateSeizableConfidentialMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: Created and initialized via CPI in handler
    #[account(mut, signer)]
    pub mint: UncheckedAccount<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}


impl<'info> CreateSeizableConfidentialMint<'info> {
    pub fn create_seizable_confidential_mint(
        ctx: Context<CreateSeizableConfidentialMint>,
        decimals: u8,
        basis_points: u16,
        maximum_fee: u64,
        withdraw_withheld_authority_elgamal_pubkey: [u8; 32],
    ) -> Result<()> {
        let extensions = [
            ExtensionType::TransferFeeConfig,
            ExtensionType::MetadataPointer,
            ExtensionType::DefaultAccountState,
            ExtensionType::MintCloseAuthority,
            ExtensionType::PermanentDelegate,
            ExtensionType::ConfidentialTransferMint,
            ExtensionType::ConfidentialTransferFeeConfig,
        ];

        let space = ExtensionType::try_calculate_account_len::<MintState>(&extensions)?;
        let lamports = Rent::get()?.minimum_balance(space);

        anchor_lang::system_program::create_account(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                anchor_lang::system_program::CreateAccount {
                    from: ctx.accounts.payer.to_account_info(),
                    to: ctx.accounts.mint.to_account_info(),
                },
            ),
            lamports,
            space as u64,
            &ctx.accounts.token_program.key(),
        )?;

        let mint_info = ctx.accounts.mint.to_account_info();
        let token_prog_info = ctx.accounts.token_program.to_account_info();
        let payer_key = ctx.accounts.payer.key();

        // 1. TransferFeeConfig
        transfer_fee_initialize(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                TransferFeeInitialize {
                    token_program_id: token_prog_info.clone(),
                    mint: mint_info.clone(),
                },
            ),
            Some(&payer_key),
            Some(&payer_key),
            basis_points,
            maximum_fee,
        )?;

        // 2. MetadataPointer (self-referential)
        metadata_pointer_initialize(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                MetadataPointerInitialize {
                    token_program_id: token_prog_info.clone(),
                    mint: mint_info.clone(),
                },
            ),
            Some(payer_key),
            Some(ctx.accounts.mint.key()),
        )?;

        // 3. DefaultAccountState (Frozen)
        default_account_state_initialize(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                DefaultAccountStateInitialize {
                    token_program_id: token_prog_info.clone(),
                    mint: mint_info.clone(),
                },
            ),
            &AccountState::Frozen,
        )?;

        // 4. MintCloseAuthority
        mint_close_authority_initialize(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                MintCloseAuthorityInitialize {
                    token_program_id: token_prog_info.clone(),
                    mint: mint_info.clone(),
                },
            ),
            Some(&payer_key),
        )?;

        // 5. PermanentDelegate (seizure authority)
        permanent_delegate_initialize(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                PermanentDelegateInitialize {
                    token_program_id: token_prog_info.clone(),
                    mint: mint_info.clone(),
                },
            ),
            &payer_key,
        )?;

        // 6. ConfidentialTransferMint with manual approval
        let ct_ix = confidential_instruction::initialize_mint(
            &ctx.accounts.token_program.key(),
            &ctx.accounts.mint.key(),
            Some(payer_key),
            false, // auto_approve_new_accounts = false
            None,
        )?;
        
        invoke(
            &ct_ix,
            &[mint_info.clone(), token_prog_info.clone()],
        )?;
        
        // 7. ConfidentialTransferFeeConfig
        let confidential_fee_ix =
            confidential_fee_instruction::initialize_confidential_transfer_fee_config(
                &ctx.accounts.token_program.key(),
                &ctx.accounts.mint.key(),
                Some(payer_key),
                &withdraw_withheld_authority_elgamal_pubkey.into(),
            )?;
        
        invoke(
            &confidential_fee_ix,
            &[mint_info.clone(), token_prog_info.clone()],
        )?;
        
        // 8. InitializeMint2
        initialize_mint2(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                InitializeMint2 {
                    mint: mint_info,
                },
            ),
            decimals,
            &payer_key,
            Some(&payer_key),
        )?;
        
        Ok(())
    }
}