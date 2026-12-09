use anchor_lang::prelude::*;

use crate::error::VerdiError;

#[derive(Accounts)]
pub struct IssueCredits<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
}

pub fn issue_credits_handler(_ctx: Context<IssueCredits>) -> Result<()> {
    err!(VerdiError::NotImplemented)
}
