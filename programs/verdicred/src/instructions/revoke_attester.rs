use anchor_lang::prelude::*;

use crate::{constants::*, error::VerdiError, state::*};

#[derive(Accounts)]
pub struct RevokeAttester<'info> {
    pub admin: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = admin @ VerdiError::NotAdmin
    )]
    pub config: Account<'info, Config>,

    #[account(
        mut,
        seeds = [ATTESTER_SEED, attester.wallet.as_ref()],
        bump = attester.bump,
        constraint = attester.authorized @ VerdiError::AttesterNotAuthorized
    )]
    pub attester: Account<'info, Attester>,
}

pub fn revoke_attester_handler(ctx: Context<RevokeAttester>) -> Result<()> {
    ctx.accounts.attester.authorized = false;
    Ok(())
}
