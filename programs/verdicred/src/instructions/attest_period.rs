use anchor_lang::prelude::*;

use crate::error::VerdiError;

#[derive(Accounts)]
pub struct AttestPeriod<'info> {
    pub attester_wallet: Signer<'info>,
}

pub fn attest_period_handler(
    _ctx: Context<AttestPeriod>,
    _approved_hash: [u8; 32],
    _approved_quantity: u64,
    _approved_methodology: u32,
) -> Result<()> {
    err!(VerdiError::NotImplemented)
}
