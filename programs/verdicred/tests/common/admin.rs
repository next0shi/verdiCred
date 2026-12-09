use anchor_lang::{
    prelude::Pubkey, solana_program::bpf_loader_upgradeable, system_program, InstructionData,
    ToAccountMetas,
};
use solana_instruction::Instruction;
use verdicred::constants::*;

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
}
