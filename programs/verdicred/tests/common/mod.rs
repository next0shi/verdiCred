#![allow(dead_code)]

use anchor_lang::{
    prelude::Pubkey, solana_program::bpf_loader_upgradeable, system_program, InstructionData,
    ToAccountMetas,
};
use litesvm::{
    types::{FailedTransactionMetadata, TransactionMetadata},
    LiteSVM,
};
use litesvm_loader::deploy_upgradeable_program;
use solana_clock::Clock;
use solana_instruction::Instruction;
use solana_keypair::{read_keypair_file, Keypair};
use solana_signer::Signer;
use solana_transaction::Transaction;
use std::path::PathBuf;
use verdicred::constants::*;

pub const BASE_TIME: i64 = 1_700_000_000;

pub struct Env {
    pub svm: LiteSVM,
    pub admin: Keypair, // payer, deployer and upgrade authority
    pub program_id: Pubkey,
}


type SendResult = Result<TransactionMetadata, FailedTransactionMetadata>;

impl Env {
    pub fn new() -> Self {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/deploy");
        let program_kp = read_keypair_file(dir.join("verdicred-keypair.json")).unwrap();
        let bytes = std::fs::read(dir.join("verdicred.so")).unwrap();

        let mut svm = LiteSVM::new();
        let admin = Keypair::new();
        svm.airdrop(&admin.pubkey(), 100_000_000_000).unwrap();
        deploy_upgradeable_program(&mut svm, &admin, &program_kp, &bytes).unwrap();

        let mut env = Env { svm, admin, program_id: program_kp.pubkey() };
        env.set_time(BASE_TIME);
        env
    }

    pub fn fund(&mut self, kp: &Keypair) {
        self.svm.airdrop(&kp.pubkey(), 10_000_000_000).unwrap();
    }

    pub fn set_time(&mut self, unix_timestamp: i64) {
        let mut clock = self.svm.get_sysvar::<Clock>();
        clock.unix_timestamp = unix_timestamp;
        self.svm.set_sysvar::<Clock>(&clock);
    }

    pub fn send(&mut self, ixs: &[Instruction], signers: &[&Keypair]) -> SendResult {
        self.svm.expire_blockhash();
        let tx = Transaction::new_signed_with_payer(
            ixs,
            Some(&signers[0].pubkey()),
            signers,
            self.svm.latest_blockhash(),
        );
        self.svm.send_transaction(tx)
    }

    pub fn send_as_admin(&mut self, ixs: &[Instruction]) -> SendResult {
        let admin = self.admin.insecure_clone();
        self.send(ixs, &[&admin])
    }

    pub fn config_pda(&self) -> Pubkey {
        Pubkey::find_program_address(&[CONFIG_SEED], &self.program_id).0
    }

    pub fn program_data(&self) -> Pubkey {
        Pubkey::find_program_address(&[self.program_id.as_ref()], &bpf_loader_upgradeable::id()).0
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
