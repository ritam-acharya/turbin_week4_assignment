use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    default_account_state_initialize, initialize_mint2, metadata_pointer_initialize,
    mint_close_authority_initialize, spl_token_2022,
    transfer_fee_initialize,
    DefaultAccountStateInitialize, InitializeMint2, MetadataPointerInitialize,
    MintCloseAuthorityInitialize, TokenInterface,
    TransferFeeInitialize,
};

use spl_token_2022::{
    extension::{
        ExtensionType
    },
    state::{ AccountState, Mint as MintState},
};

#[derive(Accounts)]
pub struct CreateRemittanceMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: Created and initialized via CPI in handler
    #[account(mut, signer)]
    pub mint: UncheckedAccount<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> CreateRemittanceMint<'info> {
    pub fn create_remittance_mint(
        ctx: Context<CreateRemittanceMint>,
        decimals: u8,
        basis_points: u16,
        maximum_fee: u64,
    ) -> Result<()> {
        let extensions = [
            ExtensionType::TransferFeeConfig,
            ExtensionType::MetadataPointer,
            ExtensionType::DefaultAccountState,
            ExtensionType::MintCloseAuthority,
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

        // 2. MetadataPointer (pointed at the mint itself)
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

        // 3. DefaultAccountState (Frozen until KYC)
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
                    token_program_id: token_prog_info,
                    mint: mint_info.clone(),
                },
            ),
            Some(&payer_key),
        )?;

        // 5. InitializeMint2 (must come after all extension initializers)
        initialize_mint2(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                InitializeMint2 { mint: mint_info },
            ),
            decimals,
            &payer_key,
            Some(&payer_key), // Freeze authority set to payer for KYC thawing
        )?;
        
        Ok(())
    }
}