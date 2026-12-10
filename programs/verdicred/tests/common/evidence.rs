use anchor_lang::{prelude::Pubkey, AnchorDeserialize, Discriminator, InstructionData, ToAccountMetas};
use base64::{engine::general_purpose::STANDARD, Engine};
use solana_instruction::Instruction;

use super::Env;

impl Env {
    /// Commit evidence for period `index` of `project`.
    pub fn ix_commit_evidence(
        &self,
        signer: &Pubkey,
        project: &Pubkey,
        index: u32,
        evidence_hash: [u8; 32],
        ipfs_cid: &str,
        proposed_quantity: u64,
    ) -> Instruction {
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::CommitEvidence {
                owner: *signer,
                project: *project,
                period: self.period_pda(project, index),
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
