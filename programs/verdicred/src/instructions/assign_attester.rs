use anchor_lang::prelude::*;

use crate::{constants::*, error::VerdiError, state::*};

#[derive(Accounts)]
pub struct AssignAttester<'info> {
    pub admin: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = admin @ VerdiError::NotAdmin
    )]
    pub config: Account<'info, Config>,

    #[account(
        mut,
        seeds = [PROJECT_SEED, project.owner.as_ref(), &project.project_id.to_le_bytes()],
        bump = project.bump
    )]
    pub project: Account<'info, Project>,

    /// The Attester being assigned. Must be authorized and must not be the project's owner.
    #[account(
        seeds = [ATTESTER_SEED, attester.wallet.as_ref()],
        bump = attester.bump,
        constraint = attester.authorized @ VerdiError::AttesterNotAuthorized,
        constraint = attester.wallet != project.owner @ VerdiError::AttesterIsProjectOwner
    )]
    pub attester: Account<'info, Attester>,

    /// The project's current assigned Attester. Required only when one is already assigned.
    #[account(
        seeds = [ATTESTER_SEED, project.assigned_attester.as_ref()],
        bump
    )]
    pub current_attester: Option<Account<'info, Attester>>,
}

pub fn assign_attester_handler(ctx: Context<AssignAttester>) -> Result<()> {
    let project = &mut ctx.accounts.project;

    if project.assigned_attester != Pubkey::default() {
        match &ctx.accounts.current_attester {
            Some(current) => {
                require!(
                    !current.authorized,
                    VerdiError::AssignedAttesterStillAuthorized
                )
            }
            // Cannot prove the current Attester is revoked, so refuse.
            None => return err!(VerdiError::AssignedAttesterStillAuthorized),
        }
    }

    project.assigned_attester = ctx.accounts.attester.wallet;
    Ok(())
}
