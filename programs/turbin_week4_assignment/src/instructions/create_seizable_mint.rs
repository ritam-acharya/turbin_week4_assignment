use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    Mint, TokenInterface
};


#[derive(Accounts)]
#[instruction(decimals: u8)]
pub struct CreateSeizableMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        mint::decimals = decimals,
        mint::authority = payer,
        mint::token_program = token_program,
        extensions::permanent_delegate::delegate = payer,
    )]
    pub mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> CreateSeizableMint<'info> {
    pub fn create_seizable_mint(_ctx: Context<CreateSeizableMint>, _decimals: u8) -> Result<()> {
        Ok(())
    }
}