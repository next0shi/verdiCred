use anchor_lang::prelude::*;

use crate::error::VerdiError;

#[derive(Accounts)]
pub struct AssignAttester<'info> {
    pub admin: Signer<'info>,
}

pub fn assign_attester_handler(_ctx: Context<AssignAttester>) -> Result<()> {
    err!(VerdiError::NotImplemented)
}
