use anchor_lang::{prelude::Pubkey, system_program, InstructionData, ToAccountMetas};
use solana_instruction::Instruction;
use verdicred::{constants::*, state::MonitoringPeriod};

use super::Env;

impl Env {
    pub fn credit_mint_pda(&self, period: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[CREDIT_MINT_SEED, period.as_ref()], &self.program_id).0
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

    pub fn owner_credit_ata(&self, owner: &Pubkey, credit_mint: &Pubkey) -> Pubkey {
        anchor_spl::associated_token::get_associated_token_address_with_program_id(
            owner,
            credit_mint,
            &anchor_spl::token_2022::ID,
        )
    }

    pub fn ix_issue(&self, owner: &Pubkey, period: &Pubkey) -> Instruction {
        let period_account: MonitoringPeriod = self.account(period);
        Instruction {
            program_id: self.program_id,
            accounts: verdicred::accounts::IssueCredits {
                owner: *owner,
                config: self.config_pda(),
                project: period_account.project,
                period: *period,
                attester: self.attester_pda(&period_account.attester),
                credit_mint: self.credit_mint_pda(period),
                owner_credit_ata: self.owner_credit_ata(owner, &self.credit_mint_pda(period)),
                token_program: anchor_spl::token_2022::ID,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: verdicred::instruction::IssueCredits {}.data(),
        }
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
                token_program: anchor_spl::token_2022::ID,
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
}
