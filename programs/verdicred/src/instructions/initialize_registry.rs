use anchor_lang::prelude::*;

use crate::{constants::*, error::VerdiError, state::*};

#[derive(Accounts)]
pub struct InitializeRegistry<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, Config>,

    #[account(constraint = program.programdata_address()? == Some(program_data.key()) @ VerdiError::NotUpgradeAuthority)]
    pub program: Program<'info, crate::program::Verdicred>,

    #[account(constraint = program_data.upgrade_authority_address == Some(admin.key()) @ VerdiError::NotUpgradeAuthority)]
    pub program_data: Account<'info, ProgramData>,

    pub system_program: Program<'info, System>,
}

pub fn initialize_registry_handler(ctx: Context<InitializeRegistry>) -> Result<()> {
    ctx.accounts.config.set_inner(Config {
        admin: ctx.accounts.admin.key(),
        bump: ctx.bumps.config,
    });
    Ok(())
}
