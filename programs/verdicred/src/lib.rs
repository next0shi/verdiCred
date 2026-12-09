use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use error::*;
pub use instructions::*;
pub use state::*;

declare_id!("7NyVafDX4v2jdpznKeTqZykjfoPM2C2WSY9Ha9A9wRdL");

#[program]
pub mod verdicred {
    use super::*;

    pub fn initialize_registry(ctx: Context<InitializeRegistry>) -> Result<()> {
        instructions::initialize_registry_handler(ctx)
    }

    pub fn authorize_attester(ctx: Context<AuthorizeAttester>, wallet: Pubkey) -> Result<()> {
        instructions::authorize_attester_handler(ctx, wallet)
    }

    pub fn revoke_attester(ctx: Context<RevokeAttester>) -> Result<()> {
        instructions::revoke_attester_handler(ctx)
    }

    pub fn assign_attester(ctx: Context<AssignAttester>) -> Result<()> {
        instructions::assign_attester_handler(ctx)
    }

    pub fn register_project(
        ctx: Context<RegisterProject>,
        project_id: u64,
        methodology_id: u32,
    ) -> Result<()> {
        instructions::register_project_handler(ctx, project_id, methodology_id)
    }

    pub fn register_period(ctx: Context<RegisterPeriod>, start: i64, end: i64) -> Result<()> {
        instructions::register_period_handler(ctx, start, end)
    }

    pub fn commit_evidence(
        ctx: Context<CommitEvidence>,
        evidence_hash: [u8; 32],
        ipfs_cid: String,
        proposed_quantity: u64,
    ) -> Result<()> {
        instructions::commit_evidence_handler(ctx, evidence_hash, ipfs_cid, proposed_quantity)
    }

    pub fn attest_period(
        ctx: Context<AttestPeriod>,
        approved_hash: [u8; 32],
        approved_quantity: u64,
        approved_methodology: u32,
    ) -> Result<()> {
        instructions::attest_period_handler(
            ctx,
            approved_hash,
            approved_quantity,
            approved_methodology,
        )
    }

    pub fn issue_credits(ctx: Context<IssueCredits>) -> Result<()> {
        instructions::issue_credits_handler(ctx)
    }

    pub fn retire_credits(
        ctx: Context<RetireCredits>,
        amount: u64,
        retirement_id: u64,
    ) -> Result<()> {
        instructions::retire_credits_handler(ctx, amount, retirement_id)
    }
}
