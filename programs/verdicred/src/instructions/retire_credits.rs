use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::{self, Token2022},
    token_interface::{Mint, TokenAccount},
};

use crate::{constants::*, error::VerdiError, state::*};

#[derive(Accounts)]
#[instruction(amount: u64, retirement_id: u64)]
pub struct RetireCredits<'info> {
    #[account(mut)]
    pub holder: Signer<'info>,

    #[account(
        seeds = [PERIOD_SEED, period.project.as_ref(), &period.index.to_le_bytes()],
        bump = period.bump,
        constraint = period.status == PeriodStatus::Issued @ VerdiError::PeriodNotAttested,
    )]
    pub period: Account<'info, MonitoringPeriod>,

    #[account(
        mut,
        seeds = [CREDIT_MINT_SEED, period.key().as_ref()],
        bump,
        constraint = credit_mint.to_account_info().owner == &anchor_spl::token_2022::ID @ VerdiError::NotVerdiCredMint,
    )]
    pub credit_mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        constraint = holder_credit_ata.to_account_info().owner == &anchor_spl::token_2022::ID @ VerdiError::NotTokenOwner,
        constraint = holder_credit_ata.mint == credit_mint.key() @ VerdiError::NotVerdiCredMint,
        constraint = holder_credit_ata.owner == holder.key() @ VerdiError::NotTokenOwner,
    )]
    pub holder_credit_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init,
        payer = holder,
        space = 8 + Retirement::INIT_SPACE,
        seeds = [
            RETIREMENT_SEED,
            credit_mint.key().as_ref(),
            holder.key().as_ref(),
            &retirement_id.to_le_bytes(),
        ],
        bump,
    )]
    pub retirement: Account<'info, Retirement>,

    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub clock: Sysvar<'info, Clock>,
}

pub fn retire_credits_handler(
    ctx: Context<RetireCredits>,
    amount: u64,
    _retirement_id: u64,
) -> Result<()> {
    require!(amount > 0, VerdiError::ZeroAmount);
    require!(
        amount <= ctx.accounts.holder_credit_ata.amount,
        VerdiError::InsufficientBalance
    );

    token_2022::burn(
        CpiContext::new(
            ctx.accounts.token_program.key(),
            token_2022::Burn {
                mint: ctx.accounts.credit_mint.to_account_info(),
                from: ctx.accounts.holder_credit_ata.to_account_info(),
                authority: ctx.accounts.holder.to_account_info(),
            },
        ),
        amount,
    )?;

    ctx.accounts.retirement.set_inner(Retirement {
        holder: ctx.accounts.holder.key(),
        credit_mint: ctx.accounts.credit_mint.key(),
        amount,
        retired_at: ctx.accounts.clock.unix_timestamp,
        bump: ctx.bumps.retirement,
    });
    Ok(())
}
