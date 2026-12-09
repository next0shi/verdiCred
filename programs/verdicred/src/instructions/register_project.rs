use anchor_lang::prelude::*;

use crate::{constants::*, state::*};

#[derive(Accounts)]
#[instruction(project_id: u64)]
pub struct RegisterProject<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + Project::INIT_SPACE,
        seeds = [PROJECT_SEED, owner.key().as_ref(), &project_id.to_le_bytes()],
        bump
    )]
    pub project: Account<'info, Project>,

    pub system_program: Program<'info, System>,
}

pub fn register_project_handler(
    ctx: Context<RegisterProject>,
    project_id: u64,
    methodology_id: u32,
) -> Result<()> {
    ctx.accounts.project.set_inner(Project {
        owner: ctx.accounts.owner.key(),
        project_id,
        methodology_id,
        assigned_attester: Pubkey::default(), // none assigned yet
        period_count: 0,
        last_period_end: 0,
        bump: ctx.bumps.project,
    });
    Ok(())
}
