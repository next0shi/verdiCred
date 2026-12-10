use anchor_lang::{
    prelude::Pubkey, solana_program::bpf_loader_upgradeable, system_program, InstructionData,
    ToAccountMetas,
};
use solana_instruction::Instruction;
use verdicred::constants::*;
use verdicred::state::Project;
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

}
