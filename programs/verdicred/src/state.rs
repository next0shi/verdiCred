use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Attester {
    pub wallet: Pubkey,
    pub authorized: bool,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Project {
    pub owner: Pubkey,
    pub project_id: u64,
    pub methodology_id: u32,
    pub assigned_attester: Pubkey, // all zeros means none assigned
    pub period_count: u32,
    pub last_period_end: i64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum PeriodStatus {
    AwaitingEvidence,
    AwaitingAttestation,
    Attested,
    Issued,
}

#[account]
#[derive(InitSpace)]
pub struct MonitoringPeriod {
    pub project: Pubkey,
    pub index: u32,
    pub start: i64,
    pub end: i64,
    pub status: PeriodStatus,
    pub evidence_hash: [u8; 32],
    #[max_len(64)]
    pub ipfs_cid: String,
    pub proposed_quantity: u64,
    pub revision: u32,
    pub approved_quantity: u64,
    pub attester: Pubkey,
    pub attested_at: i64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Retirement {
    pub holder: Pubkey,
    pub credit_mint: Pubkey,
    pub amount: u64,
    pub retired_at: i64,
    pub bump: u8,
}
