use anchor_lang::prelude::*;
use anchor_spl::token::{self, TokenAccount};

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkgMQhgG4kzFJ"); // will change after deploy

#[program]
pub mod token_gated {
    use super::*;

    pub fn check_access(ctx: Context<CheckAccess>) -> Result<()> {
        let token_account = &ctx.accounts.token_account;

        require!(
            token_account.amount > 0,
            CustomError::AccessDenied
        );

        Ok(())
    }
}

#[derive(Accounts)]
pub struct CheckAccess<'info> {
    pub token_account: Account<'info, TokenAccount>,
}

#[error_code]
pub enum CustomError {
    #[msg("You do not hold the required token")]
    AccessDenied,
}
