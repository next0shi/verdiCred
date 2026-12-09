use anchor_lang::prelude::*;

use crate::error::VerdiError;

#[derive(Accounts)]
pub struct CommitEvidence<'info> {
    pub owner: Signer<'info>,
}

pub fn commit_evidence_handler(
    _ctx: Context<CommitEvidence>,
    _evidence_hash: [u8; 32],
    _ipfs_cid: String,
    _proposed_quantity: u64,
) -> Result<()> {
    err!(VerdiError::NotImplemented)
}
