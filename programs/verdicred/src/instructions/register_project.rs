use anchor_lang::prelude::*;

use crate::error::VerdiError;

#[derive(Accounts)]
pub struct RegisterProject<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
}

pub fn register_project_handler(
    _ctx: Context<RegisterProject>,
    _project_id: u64,
    _methodology_id: u32,
) -> Result<()> {
    err!(VerdiError::NotImplemented)
}
