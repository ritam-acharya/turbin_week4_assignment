pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use instructions::*;

declare_id!("FpaapicK2G64zfL738gCpVGnkHTr7gMypg923r8urZNy");

#[program]
pub mod turbin_week4_assignment {
    use super::*;

    pub fn create_mint_declarative(
        ctx: Context<CreateMintDeclarative>,
        decimals: u8,
    ) -> Result<()> {
        create_mint_declarative::create_mint_declarative(ctx, decimals)
    }

    pub fn create_remittance_mint(
        ctx: Context<CreateRemittanceMint>,
        decimals: u8,
        basis_points: u16,
        maximum_fee: u64,
    ) -> Result<()> {
        create_remittance_mint::create_remittance_mint(ctx, decimals, basis_points, maximum_fee)
    }

    pub fn transfer_remittance(
        ctx: Context<TransferRemittance>, 
        amount: u64
    ) -> Result<()> {
        transfer_remittance::transfer_remittance(ctx, amount)
    }

    pub fn thaw_kyc_account(
        ctx: Context<ThawKycAccount>
    ) -> Result<()> {
        thaw_kyc_account::thaw_kyc_account(ctx)
    }

    pub fn create_seizable_confidential_mint(
        ctx: Context<CreateSeizableConfidentialMint>,
        decimals: u8,
        basis_points: u16,
        maximum_fee: u64,
        withdraw_withheld_authority_elgamal_pubkey: [u8; 32],
    ) -> Result<()> {
        create_seizable_confidential_mint::create_seizable_confidential_mint(ctx, decimals, basis_points, maximum_fee, withdraw_withheld_authority_elgamal_pubkey)
    }

    pub fn approve_confidential_account(
        ctx: Context<ApproveConfidentialAccount>
    ) -> Result<()> {
        approve_confidential_account::approve_confidential_account(ctx)
    }

    pub fn execute_delegated_transfer(
        ctx: Context<ExecuteDelegatedTransfer>,
        amount: u64,
    ) -> Result<()> {
        execute_delegated_transfer::execute_delegated_transfer(ctx, amount)
    }

    pub fn create_mint_with_fee(
        ctx: Context<CreateMintWithFee>,
        decimals: u8,
        basis_points: u16,
        maximum_fee: u64,
    ) -> Result<()> {
        create_mint_with_fee::create_mint_with_fee(ctx, decimals, basis_points, maximum_fee)
    }

    pub fn create_confidential_mint(
        ctx: Context<CreateConfidentialMint>,
        decimals: u8,
        auto_approve_new_accounts: bool,
    ) -> Result<()> {
        create_confidential_mint::create_confidential_mint(ctx, decimals, auto_approve_new_accounts)
    }

    pub fn create_confidential_fee_mint(
        ctx: Context<CreateConfidentialFeeMint>,
        decimals: u8,
        basis_points: u16,
        maximum_fee: u64,
        withdraw_withheld_authority_elgamal_pubkey: [u8; 32],
    ) -> Result<()> {
        create_confidential_fee_mint::create_confidential_fee_mint(ctx, decimals, basis_points, maximum_fee, withdraw_withheld_authority_elgamal_pubkey)
    }

    pub fn deposit_confidential(
        ctx: Context<DepositConfidential>,
        amount: u64,
        decimals: u8,
    ) -> Result<()> {
        deposit_confidential::deposit_confidential(ctx, amount, decimals)
    }

    pub fn apply_pending_balance(
        ctx: Context<ApplyPendingBalance>,
        expected_pending_balance_credit_counter: u64,
        new_decryptable_available_balance: [u8; AE_CIPHERTEXT_LEN],
    ) -> Result<()> {
        apply_pending_balance::apply_pending_balance(ctx, expected_pending_balance_credit_counter, new_decryptable_available_balance)
    }

    pub fn create_seizable_mint(
        ctx: Context<CreateSeizableMint>, decimals: u8
    ) -> Result<()> {
        create_seizable_mint::create_seizable_mint(ctx, decimals)
    }

    pub fn delegate_to_program(
        ctx: Context<DelegateToProgram>, amount: u64
    ) -> Result<()> {
        delegate_to_program::delegate_to_program(ctx, amount)
    }

    pub fn permanent_delegate_seize(
        ctx: Context<PermanentDelegateSeize>,
        amount: u64,
        decimals: u8,
    ) -> Result<()> {
        permanent_delegate_seize::permanent_delegate_seize(ctx, amount, decimals)
    }

    pub fn assert_supported_mint(
        ctx: Context<AssertSupportedMint>
    ) -> Result<()> {
        assert_supported_mint::assert_supported_mint(ctx)
    }
}
