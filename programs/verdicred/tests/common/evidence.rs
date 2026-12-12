use anchor_lang::{
    prelude::Pubkey, AnchorDeserialize, Discriminator, InstructionData, ToAccountMetas,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use solana_instruction::Instruction;
use verdicred::state::{MonitoringPeriod, PeriodStatus};

use super::Env;

impl Env {
    /// Commit evidence for period `index`. Passes the previous Attester's record
    /// automatically when the period is attested.
    pub fn ix_commit_evidence(
        &self,
        signer: &Pubkey,
        project: &Pubkey,
        index: u32,
        evidence_hash: [u8; 32],
        ipfs_cid: &str,
        proposed_quantity: u64,
    ) -> Instruction {
        let p: MonitoringPeriod = self.account(&self.period_pda(project, index));
        let prev = if p.status == PeriodStatus::Attested {
            Some(self.attester_pda(&p.attester))
        } else {
            None
        };
        self.ix_commit_evidence_with(
            signer,
            project,
            index,
            evidence_hash,
            ipfs_cid,
            proposed_quantity,
            prev,
        )
    }

    pub fn ix_commit_evidence_with(
        &self,
        signer: &Pubkey,
        project: &Pubkey,
        index: u32,
        evidence_hash: [u8; 32],
        ipfs_cid: &str,
        proposed_quantity: u64,
        previous_attester: Option<Pubkey>,
    ) -> Instruction {
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::CommitEvidence {
                owner: *signer,
                project: *project,
                period: self.period_pda(project, index),
                previous_attester,
            }
            .to_account_metas(None),
            data: verdicred::instruction::CommitEvidence {
                evidence_hash,
                ipfs_cid: ipfs_cid.to_string(),
                proposed_quantity,
            }
            .data(),
        }
    }
}

/// Decodes every event of type T found in a transaction's logs.
pub fn events<T: AnchorDeserialize + Discriminator>(logs: &[String]) -> Vec<T> {
    logs.iter()
        .filter_map(|l| l.strip_prefix("Program data: "))
        .filter_map(|b64| STANDARD.decode(b64).ok())
        .filter(|bytes| bytes.starts_with(T::DISCRIMINATOR))
        .map(|bytes| T::try_from_slice(&bytes[T::DISCRIMINATOR.len()..]).unwrap())
        .collect()
}
