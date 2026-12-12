// Seeded-state helpers go here.
use anchor_lang::prelude::Pubkey;
use solana_signer::Signer;
use verdicred::{constants::*, state::*};

use super::{Env, BASE_TIME};

impl Env {
    pub fn seed_config(&mut self) -> Pubkey {
        let (key, bump) = Pubkey::find_program_address(&[CONFIG_SEED], &self.program_id);
        let admin = self.admin.pubkey();
        self.put_account(&key, &Config { admin, bump });
        key
    }

    pub fn seed_attester(&mut self, wallet: &Pubkey, authorized: bool) -> Pubkey {
        let (key, bump) =
            Pubkey::find_program_address(&[ATTESTER_SEED, wallet.as_ref()], &self.program_id);
        self.put_account(
            &key,
            &Attester {
                wallet: *wallet,
                authorized,
                bump,
            },
        );
        key
    }

    /// A project with no periods yet. Pass Pubkey::default() for no assigned Attester.
    pub fn seed_project(
        &mut self,
        owner: &Pubkey,
        project_id: u64,
        methodology_id: u32,
        assigned_attester: Pubkey,
    ) -> Pubkey {
        let (key, bump) = Pubkey::find_program_address(
            &[PROJECT_SEED, owner.as_ref(), &project_id.to_le_bytes()],
            &self.program_id,
        );
        self.put_account(
            &key,
            &Project {
                owner: *owner,
                project_id,
                methodology_id,
                assigned_attester,
                period_count: 0,
                last_period_end: 0,
                bump,
            },
        );
        key
    }

    /// A period with no evidence yet. Also updates the project's counters.
    pub fn seed_period(
        &mut self,
        project: &Pubkey,
        index: u32,
        start: i64,
        end: i64,
        status: PeriodStatus,
    ) -> Pubkey {
        let (key, bump) = Pubkey::find_program_address(
            &[PERIOD_SEED, project.as_ref(), &index.to_le_bytes()],
            &self.program_id,
        );
        self.put_account(
            &key,
            &MonitoringPeriod {
                project: *project,
                index,
                start,
                end,
                status,
                evidence_hash: [0u8; 32],
                ipfs_cid: String::new(),
                proposed_quantity: 0,
                revision: 0,
                approved_quantity: 0,
                attester: Pubkey::default(),
                attested_at: 0,
                bump,
            },
        );
        let mut p: Project = self.account(project);
        p.period_count = index + 1;
        p.last_period_end = end;
        self.put_account(project, &p);
        key
    }

    /// An ended period that is already attested and ready for issuance.
    pub fn seed_attested_period(
        &mut self,
        project: &Pubkey,
        index: u32,
        attester_wallet: &Pubkey,
        quantity: u64,
    ) -> Pubkey {
        let start = BASE_TIME - 90 * 86_400;
        let end = BASE_TIME - 1;
        let key = self.seed_period(project, index, start, end, PeriodStatus::Attested);
        let mut p: MonitoringPeriod = self.account(&key);
        p.evidence_hash = [7u8; 32];
        p.ipfs_cid = "bafy-test-cid".to_string();
        p.proposed_quantity = quantity;
        p.revision = 1;
        p.approved_quantity = quantity;
        p.attester = *attester_wallet;
        p.attested_at = BASE_TIME;
        self.put_account(&key, &p);
        key
    }
}
