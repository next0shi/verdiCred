use anchor_lang::prelude::*;

use crate::{constants::*, error::VerdiError, state::*};

#[event]
pub struct EvidenceReplaced {
    pub project: Pubkey,
    pub period: Pubkey,
    pub revision: u32, // revision number of the new commitment
    pub replaced_hash: [u8; 32],
    pub new_hash: [u8; 32],
}

#[derive(Accounts)]
pub struct CommitEvidence<'info> {
    pub owner: Signer<'info>,

    #[account(
        seeds = [PROJECT_SEED, project.owner.as_ref(), &project.project_id.to_le_bytes()],
        bump = project.bump,
        has_one = owner @ VerdiError::NotProjectOwner
    )]
    pub project: Account<'info, Project>,

    #[account(
        mut,
        seeds = [PERIOD_SEED, project.key().as_ref(), &period.index.to_le_bytes()],
        bump = period.bump,
        constraint = period.project == project.key()
    )]
    pub period: Account<'info, MonitoringPeriod>,
}

pub fn commit_evidence_handler(
    ctx: Context<CommitEvidence>,
    evidence_hash: [u8; 32],
    ipfs_cid: String,
    proposed_quantity: u64,
) -> Result<()> {
    let period = &mut ctx.accounts.period;



    match period.status {
        PeriodStatus::Attested => return err!(VerdiError::PeriodAlreadyAttested),
        PeriodStatus::Issued => return err!(VerdiError::PeriodAlreadyIssued),
        PeriodStatus::AwaitingEvidence | PeriodStatus::AwaitingAttestation => {}
    }

    let now = Clock::get()?.unix_timestamp;
    require!(now >= period.end, VerdiError::PeriodNotEnded);
    require!(proposed_quantity > 0, VerdiError::ZeroQuantity);
    require!(!ipfs_cid.is_empty(), VerdiError::EmptyCid);
    require!(ipfs_cid.len() <= MAX_CID_LEN, VerdiError::CidTooLong);

    let new_revision = period.revision.checked_add(1).ok_or(ProgramError::ArithmeticOverflow)?;

    if period.status == PeriodStatus::AwaitingAttestation {
        emit!(EvidenceReplaced {
            project: ctx.accounts.project.key(),
            period: period.key(),
            revision: new_revision,
            replaced_hash: period.evidence_hash,
            new_hash: evidence_hash,
        });
    }

    period.evidence_hash = evidence_hash;
    period.ipfs_cid = ipfs_cid;
    period.proposed_quantity = proposed_quantity;
    period.revision = new_revision;
    period.status = PeriodStatus::AwaitingAttestation;
    Ok(())
}
