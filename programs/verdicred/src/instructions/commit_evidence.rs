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

    /// Attester record of the wallet that attested this period.
    /// Only needed when the period is Attested (REQ-17, REQ-51).
    /// Pass the program id when the period is not Attested.
    pub previous_attester: Option<Account<'info, Attester>>,
}

pub fn commit_evidence_handler(
    ctx: Context<CommitEvidence>,
    evidence_hash: [u8; 32],
    ipfs_cid: String,
    proposed_quantity: u64,
) -> Result<()> {
    let status = ctx.accounts.period.status;

    // REQ-50: an issued period can never take new evidence.
    require!(status != PeriodStatus::Issued, VerdiError::PeriodAlreadyIssued);

    // REQ-17 / REQ-51: an attested period is locked only while its Attester is still authorized.
    // If that Attester has been revoked, the new commit is allowed and the period goes back
    // to AwaitingAttestation.
    if status == PeriodStatus::Attested {
        let previous = ctx
            .accounts
            .previous_attester
            .as_ref()
            .ok_or(VerdiError::PeriodAlreadyAttested)?;
        let (expected, _) = Pubkey::find_program_address(
            &[ATTESTER_SEED, ctx.accounts.period.attester.as_ref()],
            ctx.program_id,
        );
        require_keys_eq!(previous.key(), expected, VerdiError::PeriodAlreadyAttested);
        require!(!previous.authorized, VerdiError::PeriodAlreadyAttested);
    }

    let now = Clock::get()?.unix_timestamp;
    let period = &mut ctx.accounts.period;
    require!(now >= period.end, VerdiError::PeriodNotEnded);
    require!(proposed_quantity > 0, VerdiError::ZeroQuantity);
    require!(!ipfs_cid.is_empty(), VerdiError::EmptyCid);
    require!(ipfs_cid.len() <= MAX_CID_LEN, VerdiError::CidTooLong);

    let new_revision = period.revision.checked_add(1).ok_or(ProgramError::ArithmeticOverflow)?;

    if status == PeriodStatus::AwaitingAttestation || status == PeriodStatus::Attested {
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
    if status == PeriodStatus::Attested {
        // The old approval no longer stands behind this evidence.
        period.approved_quantity = 0;
        period.attester = Pubkey::default();
        period.attested_at = 0;
    }
    Ok(())
}
