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

    /// The Attester who attested this period. Needed only when the period is Attested,
    /// to prove they have been revoked (REQ-17, REQ-51).
    #[account(
        seeds = [ATTESTER_SEED, period.attester.as_ref()],
        bump
    )]
    pub previous_attester: Option<Account<'info, Attester>>,
}

pub fn commit_evidence_handler(
    ctx: Context<CommitEvidence>,
    evidence_hash: [u8; 32],
    ipfs_cid: String,
    proposed_quantity: u64,
) -> Result<()> {
    let period = &mut ctx.accounts.period;

    match period.status {
        PeriodStatus::Issued => return err!(VerdiError::PeriodAlreadyIssued),
        PeriodStatus::Attested => match &ctx.accounts.previous_attester {
            // The Attester was revoked, so their approval no longer counts (REQ-51).
            Some(prev) if !prev.authorized => {}
            // Attested by an Attester who is still authorized (REQ-17).
            _ => return err!(VerdiError::PeriodAlreadyAttested),
        },
        PeriodStatus::AwaitingEvidence | PeriodStatus::AwaitingAttestation => {}
    }

    let now = Clock::get()?.unix_timestamp;
    let period = &mut ctx.accounts.period;
    require!(now >= period.end, VerdiError::PeriodNotEnded);
    require!(proposed_quantity > 0, VerdiError::ZeroQuantity);
    require!(!ipfs_cid.is_empty(), VerdiError::EmptyCid);
    require!(ipfs_cid.len() <= MAX_CID_LEN, VerdiError::CidTooLong);

    let new_revision = period.revision.checked_add(1).ok_or(ProgramError::ArithmeticOverflow)?;

    if period.status != PeriodStatus::AwaitingEvidence {
        emit!(EvidenceReplaced {
            project: ctx.accounts.project.key(),
            period: period.key(),
            revision: new_revision,
            replaced_hash: period.evidence_hash,
            new_hash: evidence_hash,
        });
    }

    // Any earlier attestation is discarded.
    period.approved_quantity = 0;
    period.attester = Pubkey::default();
    period.attested_at = 0;

    period.evidence_hash = evidence_hash;
    period.ipfs_cid = ipfs_cid;
    period.proposed_quantity = proposed_quantity;
    period.revision = new_revision;
    period.status = PeriodStatus::AwaitingAttestation;
    if status == PeriodStatus::Attested {
        // The old approval no longer stands behind this evidence.
        period.approved_quantity = 0;
        period.attester = Pubkey::default();
        period.attested_at = 0;
    }
    Ok(())
}
