use anchor_lang::prelude::*;

use crate::{constants::*, error::VerdiError, state::*};

#[derive(Accounts)]
#[instruction(wallet: Pubkey)]
pub struct AuthorizeAttester<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = admin @ VerdiError::NotAdmin
    )]
    pub config: Account<'info, Config>,

    #[account(
        init,
        payer = admin,
        space = 8 + Attester::INIT_SPACE,
        seeds = [ATTESTER_SEED, wallet.as_ref()],
        bump
    )]
    pub attester: Account<'info, Attester>,

    pub system_program: Program<'info, System>,
}

pub fn authorize_attester_handler(ctx: Context<AuthorizeAttester>, wallet: Pubkey) -> Result<()> {
    ctx.accounts.attester.set_inner(Attester {
        wallet,
        authorized: true,
        bump: ctx.bumps.attester,
    });
    Ok(())
}
