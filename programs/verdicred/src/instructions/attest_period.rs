use anchor_lang::prelude::*;

use crate::{constants::*, error::VerdiError, state::*};

#[derive(Accounts)]
pub struct AttestPeriod<'info> {
    pub attester_wallet: Signer<'info>,

    /// The signer's own Attester record. Must be authorized (REQ-18).
    #[account(
        seeds = [ATTESTER_SEED, attester_wallet.key().as_ref()],
        bump = attester.bump,
        constraint = attester.authorized @ VerdiError::NotAuthorizedAttester
    )]
    pub attester: Account<'info, Attester>,

    #[account(
        seeds = [PROJECT_SEED, project.owner.as_ref(), &project.project_id.to_le_bytes()],
        bump = project.bump
    )]
    pub project: Account<'info, Project>,

    #[account(
        mut,
        seeds = [PERIOD_SEED, project.key().as_ref(), &period.index.to_le_bytes()],
        bump = period.bump,
        constraint = period.project == project.key()
    )]
    pub period: Account<'info, MonitoringPeriod>,

    /// The Attester who attested this period before. Needed only for re-attestation (REQ-22).
    #[account(
        seeds = [ATTESTER_SEED, period.attester.as_ref()],
        bump
    )]
    pub previous_attester: Option<Account<'info, Attester>>,
}

pub fn attest_period_handler(
    ctx: Context<AttestPeriod>,
    approved_hash: [u8; 32],
    approved_quantity: u64,
    approved_methodology: u32,
) -> Result<()> {
    let project = &ctx.accounts.project;
    let wallet = ctx.accounts.attester_wallet.key();

    require!(
        project.assigned_attester != Pubkey::default(),
        VerdiError::NoAssignedAttester
    );
    require!(
        project.assigned_attester == wallet,
        VerdiError::NotAssignedAttester
    );

    let period = &mut ctx.accounts.period;
    match period.status {
        PeriodStatus::AwaitingEvidence => return err!(VerdiError::NoEvidenceCommitted),
        PeriodStatus::Issued => return err!(VerdiError::PeriodAlreadyIssued),
        PeriodStatus::Attested => match &ctx.accounts.previous_attester {
            // Re-attestation is allowed only when the earlier Attester has been revoked.
            Some(prev) if !prev.authorized => {}
            _ => return err!(VerdiError::AlreadyAttested),
        },
        PeriodStatus::AwaitingAttestation => {}
    }

    require!(
        approved_hash == period.evidence_hash,
        VerdiError::EvidenceHashMismatch
    );
    require!(
        approved_quantity == period.proposed_quantity,
        VerdiError::QuantityMismatch
    );
    require!(
        approved_methodology == project.methodology_id,
        VerdiError::MethodologyMismatch
    );

    period.approved_quantity = approved_quantity;
    period.attester = wallet;
    period.attested_at = Clock::get()?.unix_timestamp;
    period.status = PeriodStatus::Attested;
    Ok(())
}
