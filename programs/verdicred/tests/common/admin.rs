use anchor_lang::{
    prelude::Pubkey, solana_program::bpf_loader_upgradeable, system_program, InstructionData,
    ToAccountMetas,
};
use solana_instruction::Instruction;
use verdicred::constants::*;
use verdicred::state::{MonitoringPeriod, PeriodStatus, Project};
use super::Env;

impl Env {
    pub fn program_data(&self) -> Pubkey {
        Pubkey::find_program_address(&[self.program_id.as_ref()], &bpf_loader_upgradeable::id()).0
    }

    pub fn attester_pda(&self, wallet: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[ATTESTER_SEED, wallet.as_ref()], &self.program_id).0
    }

    pub fn ix_initialize(&self, signer: &Pubkey) -> Instruction {
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::InitializeRegistry {
                admin: *signer,
                config: self.config_pda(),
                program: self.program_id,
                program_data: self.program_data(),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: verdicred::instruction::InitializeRegistry {}.data(),
        }
    }

    pub fn ix_authorize(&self, signer: &Pubkey, wallet: &Pubkey) -> Instruction {
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::AuthorizeAttester {
                admin: *signer,
                config: self.config_pda(),
                attester: self.attester_pda(wallet),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: verdicred::instruction::AuthorizeAttester { wallet: *wallet }.data(),
        }
    }

    pub fn ix_revoke(&self, signer: &Pubkey, wallet: &Pubkey) -> Instruction {
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::RevokeAttester {
                admin: *signer,
                config: self.config_pda(),
                attester: self.attester_pda(wallet),
            }
            .to_account_metas(None),
            data: verdicred::instruction::RevokeAttester {}.data(),
        }
    }

    pub fn ix_assign_with(
        &self,
        signer: &Pubkey,
        project: &Pubkey,
        wallet: &Pubkey,
        current: Option<Pubkey>,
    ) -> Instruction {
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::AssignAttester {
                admin: *signer,
                config: self.config_pda(),
                project: *project,
                attester: self.attester_pda(wallet),
                current_attester: current,
            }
            .to_account_metas(None),
            data: verdicred::instruction::AssignAttester {}.data(),
        }
    }

    /// Passes the current Attester's record automatically when one is assigned.
    pub fn ix_assign(&self, signer: &Pubkey, project: &Pubkey, wallet: &Pubkey) -> Instruction {
        let p: Project = self.account(project);
        let current = if p.assigned_attester == Pubkey::default() {
            None
        } else {
            Some(self.attester_pda(&p.assigned_attester))
        };
        self.ix_assign_with(signer, project, wallet, current)
    }

    /// Attest period `index` of `project`. Passes the previous Attester's record
    /// automatically when the period is already attested.
    pub fn ix_attest(
        &self,
        signer: &Pubkey,
        project: &Pubkey,
        index: u32,
        hash: [u8; 32],
        quantity: u64,
        methodology: u32,
    ) -> Instruction {
        let p: MonitoringPeriod = self.account(&self.period_pda(project, index));
        let prev = if p.status == PeriodStatus::Attested {
            Some(self.attester_pda(&p.attester))
        } else {
            None
        };
        self.ix_attest_with(signer, project, index, hash, quantity, methodology, prev)
    }

    pub fn ix_attest_with(
        &self,
        signer: &Pubkey,
        project: &Pubkey,
        index: u32,
        hash: [u8; 32],
        quantity: u64,
        methodology: u32,
        previous_attester: Option<Pubkey>,
    ) -> Instruction {
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::AttestPeriod {
                attester_wallet: *signer,
                attester: self.attester_pda(signer),
                project: *project,
                period: self.period_pda(project, index),
                previous_attester,
            }
            .to_account_metas(None),
            data: verdicred::instruction::AttestPeriod {
                approved_hash: hash,
                approved_quantity: quantity,
                approved_methodology: methodology,
            }
            .data(),
        }
    }

}
