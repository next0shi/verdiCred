use anchor_lang::prelude::*;

use crate::error::VerdiError;

#[derive(Accounts)]
pub struct RetireCredits<'info> {
    #[account(mut)]
    pub holder: Signer<'info>,
}

pub fn retire_credits_handler(
    _ctx: Context<RetireCredits>,
    _amount: u64,
    _retirement_id: u64,
) -> Result<()> {
    err!(VerdiError::NotImplemented)
}
