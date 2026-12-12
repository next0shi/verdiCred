// Owner: Wayan. Env helpers for IX-04 and IX-05 go here
// (project_pda, period_pda, ix_register_project, ix_register_period).
use anchor_lang::{prelude::Pubkey, system_program, InstructionData, ToAccountMetas};
use solana_instruction::Instruction;
use verdicred::{constants::*, state::Project};

use super::Env;

impl Env {
    pub fn project_pda(&self, owner: &Pubkey, project_id: u64) -> Pubkey {
        Pubkey::find_program_address(
            &[PROJECT_SEED, owner.as_ref(), &project_id.to_le_bytes()],
            &self.program_id,
        )
        .0
    }

    pub fn period_pda(&self, project: &Pubkey, index: u32) -> Pubkey {
        Pubkey::find_program_address(
            &[PERIOD_SEED, project.as_ref(), &index.to_le_bytes()],
            &self.program_id,
        )
        .0
    }

    pub fn ix_register_project(
        &self,
        owner: &Pubkey,
        project_id: u64,
        methodology_id: u32,
    ) -> Instruction {
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::RegisterProject {
                owner: *owner,
                project: self.project_pda(owner, project_id),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: verdicred::instruction::RegisterProject {
                project_id,
                methodology_id,
            }
            .data(),
        }
    }

    /// Registers the next period of `project`. The period index is read from chain,
    /// so tests only choose who signs and the dates.
    pub fn ix_register_period(
        &self,
        signer: &Pubkey,
        project: &Pubkey,
        start: i64,
        end: i64,
    ) -> Instruction {
        let p: Project = self.account(project);
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::RegisterPeriod {
                owner: *signer,
                project: *project,
                period: self.period_pda(project, p.period_count),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: verdicred::instruction::RegisterPeriod { start, end }.data(),
        }
    }
}
