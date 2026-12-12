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
        associated_token::get_associated_token_address_with_program_id(
            wallet,
            mint,
            &token_2022::ID,
        )
    }

    pub fn owner_credit_ata(&self, owner: &Pubkey, credit_mint: &Pubkey) -> Pubkey {
        self.credit_ata(owner, credit_mint)
    }

    pub fn retirement_pda(
        &self,
        credit_mint: &Pubkey,
        holder: &Pubkey,
        retirement_id: u64,
    ) -> Pubkey {
        Pubkey::find_program_address(
            &[
                RETIREMENT_SEED,
                credit_mint.as_ref(),
                holder.as_ref(),
                &retirement_id.to_le_bytes(),
            ],
            &self.program_id,
        )
        .0
    }

    /// Issue period `index` of `project`. Passes the recorded Attester's record
    /// automatically when the period is attested.
    pub fn ix_issue_for(&self, owner: &Pubkey, project: &Pubkey, index: u32) -> Instruction {
        let p: MonitoringPeriod = self.account(&self.period_pda(project, index));
        let attester = if p.status == PeriodStatus::Attested {
            Some(self.attester_pda(&p.attester))
        } else {
            None
        };
        self.ix_issue_for_with(owner, project, index, attester)
    }

    pub fn ix_issue_for_with(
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

    /// Same signature as before, for the ix_09 tests: the project and index are read from the period.
    pub fn ix_issue(&self, owner: &Pubkey, period: &Pubkey) -> Instruction {
        let p: MonitoringPeriod = self.account(period);
        self.ix_issue_for(owner, &p.project, p.index)
    }

    pub fn ix_retire(
        &self,
        holder: &Pubkey,
        period: &Pubkey,
        amount: u64,
        retirement_id: u64,
    ) -> Instruction {
        let credit_mint = self.credit_mint_pda(period);
        let holder_credit_ata = self.owner_credit_ata(holder, &credit_mint);
        self.ix_retire_with_mint(
            holder,
            period,
            &credit_mint,
            &holder_credit_ata,
            amount,
            retirement_id,
        )
    }

    pub fn ix_retire_with_mint(
        &self,
        holder: &Pubkey,
        period: &Pubkey,
        credit_mint: &Pubkey,
        holder_credit_ata: &Pubkey,
        amount: u64,
        retirement_id: u64,
    ) -> Instruction {
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::RetireCredits {
                holder: *holder,
                period: *period,
                credit_mint: *credit_mint,
                holder_credit_ata: *holder_credit_ata,
                retirement: self.retirement_pda(credit_mint, holder, retirement_id),
                token_program: token_2022::ID,
                system_program: system_program::ID,
                clock: solana_clock::sysvar::ID,
            }
            .to_account_metas(None),
            data: verdicred::instruction::RetireCredits {
                amount,
                retirement_id,
            }
            .data(),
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
