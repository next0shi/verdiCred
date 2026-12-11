use anchor_lang::{prelude::Pubkey, system_program, InstructionData, ToAccountMetas};
use anchor_spl::{associated_token, token_2022};
use solana_instruction::Instruction;
use verdicred::{constants::*, state::*};

use super::Env;

impl Env {
    pub fn credit_mint_pda(&self, period: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[CREDIT_MINT_SEED, period.as_ref()], &self.program_id).0
    }

    pub fn credit_ata(&self, wallet: &Pubkey, mint: &Pubkey) -> Pubkey {
        associated_token::get_associated_token_address_with_program_id(wallet, mint, &token_2022::ID)
    }

    /// Issue credits for period `index`. Passes the recorded Attester's record
    /// automatically when the period is attested.
    pub fn ix_issue(&self, owner: &Pubkey, project: &Pubkey, index: u32) -> Instruction {
        let p: MonitoringPeriod = self.account(&self.period_pda(project, index));
        let attester = if p.status == PeriodStatus::Attested {
            Some(self.attester_pda(&p.attester))
        } else {
            None
        };
        self.ix_issue_with(owner, project, index, attester)
    }

    pub fn ix_issue_with(
        &self,
        owner: &Pubkey,
        project: &Pubkey,
        index: u32,
        attester: Option<Pubkey>,
    ) -> Instruction {
        let period = self.period_pda(project, index);
        let mint = self.credit_mint_pda(&period);
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::IssueCredits {
                owner: *owner,
                config: self.config_pda(),
                project: *project,
                period,
                attester,
                credit_mint: mint,
                owner_credit_ata: self.credit_ata(owner, &mint),
                token_program: token_2022::ID,
                associated_token_program: associated_token::ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: verdicred::instruction::IssueCredits {}.data(),
        }
    }

    // Raw readers. They work whether or not the token account has extensions.
    fn data_of(&self, key: &Pubkey) -> Vec<u8> {
        self.svm.get_account(key).expect("account missing").data
    }

    pub fn token_amount(&self, token_account: &Pubkey) -> u64 {
        let d = self.data_of(token_account);
        u64::from_le_bytes(d[64..72].try_into().unwrap())
    }

    pub fn mint_supply(&self, mint: &Pubkey) -> u64 {
        let d = self.data_of(mint);
        u64::from_le_bytes(d[36..44].try_into().unwrap())
    }

    pub fn mint_decimals(&self, mint: &Pubkey) -> u8 {
        self.data_of(mint)[44]
    }

    pub fn mint_authority_is_set(&self, mint: &Pubkey) -> bool {
        let d = self.data_of(mint);
        u32::from_le_bytes(d[0..4].try_into().unwrap()) != 0
    }

    pub fn freeze_authority_is_set(&self, mint: &Pubkey) -> bool {
        let d = self.data_of(mint);
        u32::from_le_bytes(d[46..50].try_into().unwrap()) != 0
    }
}
