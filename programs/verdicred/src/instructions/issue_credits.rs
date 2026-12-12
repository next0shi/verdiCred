use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_2022::{
        mint_to, set_authority, spl_token_2022::instruction::AuthorityType, MintTo, SetAuthority,
        Token2022,
    },
    token_interface::{Mint, TokenAccount},
};

use crate::{constants::*, error::VerdiError, state::*};

#[derive(Accounts)]
pub struct IssueCredits<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    /// Signs the mint through its PDA seeds. It is the mint authority until issuance ends.
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,

    #[account(
        seeds = [PROJECT_SEED, project.owner.as_ref(), &project.project_id.to_le_bytes()],
        bump = project.bump,
        has_one = owner @ VerdiError::NotProjectOwner
    )]
    pub project: Account<'info, Project>,

    // These constraints run before the mint is created, so refusals come first.
    #[account(
        mut,
        seeds = [PERIOD_SEED, project.key().as_ref(), &period.index.to_le_bytes()],
        bump = period.bump,
        constraint = period.project == project.key(),
        constraint = period.status != PeriodStatus::Issued @ VerdiError::PeriodAlreadyIssued,
        constraint = period.status == PeriodStatus::Attested @ VerdiError::PeriodNotAttested
    )]
    pub period: Account<'info, MonitoringPeriod>,

    /// The record of the Attester who approved this period. Required (REQ-38).
    #[account(seeds = [ATTESTER_SEED, period.attester.as_ref()], bump)]
    pub attester: Option<Account<'info, Attester>>,

    #[account(
        init,
        payer = owner,
        seeds = [CREDIT_MINT_SEED, period.key().as_ref()],
        bump,
        mint::decimals = 0,
        mint::authority = config,
        mint::token_program = token_program
    )]
    pub credit_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = owner,
        associated_token::mint = credit_mint,
        associated_token::authority = owner,
        associated_token::token_program = token_program
    )]
    pub owner_credit_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn issue_credits_handler(ctx: Context<IssueCredits>) -> Result<()> {
    // The Attester who approved this period must still be authorized (REQ-38).
    require!(
        ctx.accounts
            .attester
            .as_ref()
            .map_or(false, |a| a.authorized),
        VerdiError::AttesterNoLongerAuthorized
    );

    let amount = ctx.accounts.period.approved_quantity;
    let bump = ctx.accounts.config.bump;
    let signer: &[&[&[u8]]] = &[&[CONFIG_SEED, &[bump]]];
    let token_program = ctx.accounts.token_program.key();

    mint_to(
        CpiContext::new_with_signer(
            token_program,
            MintTo {
                mint: ctx.accounts.credit_mint.to_account_info(),
                to: ctx.accounts.owner_credit_ata.to_account_info(),
                authority: ctx.accounts.config.to_account_info(),
            },
            signer,
        ),
        amount,
    )?;

    // Nothing can mint from this mint again, whatever happens to the status.
    set_authority(
        CpiContext::new_with_signer(
            token_program,
            SetAuthority {
                current_authority: ctx.accounts.config.to_account_info(),
                account_or_mint: ctx.accounts.credit_mint.to_account_info(),
            },
            signer,
        ),
        AuthorityType::MintTokens,
        None,
    )?;

    ctx.accounts.period.status = PeriodStatus::Issued;
    Ok(())
}
