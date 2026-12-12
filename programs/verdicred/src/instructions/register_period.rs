use anchor_lang::prelude::*;

use crate::{constants::*, error::VerdiError, state::*};

#[derive(Accounts)]
pub struct RegisterPeriod<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [PROJECT_SEED, project.owner.as_ref(), &project.project_id.to_le_bytes()],
        bump = project.bump,
        has_one = owner @ VerdiError::NotProjectOwner
    )]
    pub project: Account<'info, Project>,

    #[account(
        init,
        payer = owner,
        space = 8 + MonitoringPeriod::INIT_SPACE,
        seeds = [PERIOD_SEED, project.key().as_ref(), &project.period_count.to_le_bytes()],
        bump
    )]
    pub period: Account<'info, MonitoringPeriod>,

    pub system_program: Program<'info, System>,
}

pub fn register_period_handler(ctx: Context<RegisterPeriod>, start: i64, end: i64) -> Result<()> {
    require!(end > start, VerdiError::InvalidPeriodRange);

    let project = &mut ctx.accounts.project;
    if project.period_count > 0 {
        require!(
            start >= project.last_period_end,
            VerdiError::PeriodStartsBeforeLatestEnd
        );
    }

    ctx.accounts.period.set_inner(MonitoringPeriod {
        project: project.key(),
        index: project.period_count,
        start,
        end,
        status: PeriodStatus::AwaitingEvidence,
        evidence_hash: [0u8; 32],
        ipfs_cid: String::new(),
        proposed_quantity: 0,
        revision: 0,
        approved_quantity: 0,
        attester: Pubkey::default(),
        attested_at: 0,
        bump: ctx.bumps.period,
    });

    project.period_count = project
        .period_count
        .checked_add(1)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    project.last_period_end = end;
    Ok(())
}
