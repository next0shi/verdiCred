use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_2022::{self, spl_token_2022::instruction::AuthorityType, Token2022},
    token_interface::{Mint, TokenAccount},
};

use crate::{constants::*, error::VerdiError, state::*};

#[derive(Accounts)]
pub struct IssueCredits<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
    )]
    pub config: Account<'info, Config>,

    #[account(
        seeds = [PROJECT_SEED, owner.key().as_ref(), &project.project_id.to_le_bytes()],
        bump = project.bump,
        has_one = owner @ VerdiError::NotProjectOwner,
    )]
    pub project: Account<'info, Project>,

    #[account(
        mut,
        seeds = [PERIOD_SEED, project.key().as_ref(), &period.index.to_le_bytes()],
        bump = period.bump,
        has_one = project,
        constraint = period.status != PeriodStatus::Issued @ VerdiError::PeriodAlreadyIssued,
        constraint = period.status == PeriodStatus::Attested @ VerdiError::PeriodNotAttested,
    )]
    pub period: Account<'info, MonitoringPeriod>,

    #[account(
        seeds = [ATTESTER_SEED, period.attester.as_ref()],
        bump = attester.bump,
        constraint = attester.authorized @ VerdiError::AttesterNoLongerAuthorized,
    )]
    pub attester: Account<'info, Attester>,

    #[account(
        init,
        payer = owner,
        mint::token_program = token_program,
        mint::decimals = 0,
        mint::authority = config,
        seeds = [CREDIT_MINT_SEED, period.key().as_ref()],
        bump,
    )]
    pub credit_mint: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        init,
        payer = owner,
        associated_token::mint = credit_mint,
        associated_token::authority = owner,
        associated_token::token_program = token_program,
    )]
    pub owner_credit_ata: Box<InterfaceAccount<'info, TokenAccount>>,

    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn issue_credits_handler(ctx: Context<IssueCredits>) -> Result<()> {
    let approved_quantity = ctx.accounts.period.approved_quantity;
    require!(approved_quantity > 0, VerdiError::ZeroQuantity);

    let config_seeds: &[&[u8]] = &[CONFIG_SEED, &[ctx.accounts.config.bump]];

    token_2022::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            token_2022::MintTo {
                mint: ctx.accounts.credit_mint.to_account_info(),
                to: ctx.accounts.owner_credit_ata.to_account_info(),
                authority: ctx.accounts.config.to_account_info(),
            },
            &[config_seeds],
        ),
        approved_quantity,
    )?;

    token_2022::set_authority(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            token_2022::SetAuthority {
                current_authority: ctx.accounts.config.to_account_info(),
                account_or_mint: ctx.accounts.credit_mint.to_account_info(),
            },
            &[config_seeds],
        ),
        AuthorityType::MintTokens,
        None,
    )?;

    ctx.accounts.period.status = PeriodStatus::Issued;
    Ok(())
}
