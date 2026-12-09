use anchor_lang::prelude::*;

use crate::error::VerdiError;

#[derive(Accounts)]
pub struct RegisterPeriod<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
}

pub fn register_period_handler(_ctx: Context<RegisterPeriod>, _start: i64, _end: i64) -> Result<()> {
    err!(VerdiError::NotImplemented)
}
