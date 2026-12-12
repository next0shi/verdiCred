mod common;

use anchor_lang::prelude::Pubkey;
use common::*;
use litesvm_token::{
    get_spl_account,
    spl_token::state::{Account as TokenAccount, Mint},
    CreateAssociatedTokenAccount, CreateMint, Transfer,
};
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::{MonitoringPeriod, Retirement};

struct Fixture {
    env: Env,
    owner: Keypair,
    period: Pubkey,
    mint: Pubkey,
    ata: Pubkey,
}

fn issued_fixture(quantity: u64) -> Fixture {
    let mut env = Env::new();
    let owner = Keypair::new();
    let attester = Keypair::new();
    env.fund(&owner);
    env.seed_config();
    env.seed_attester(&attester.pubkey(), true);
    let project = env.seed_project(&owner.pubkey(), 1, 7, attester.pubkey());
    let period = env.seed_attested_period(&project, 0, &attester.pubkey(), quantity);
    let mint = env.credit_mint_pda(&period);
    let ata = env.owner_credit_ata(&owner.pubkey(), &mint);
    let ix = env.ix_issue(&owner.pubkey(), &period);
    env.send(&[ix], &[&owner]).unwrap();
    Fixture {
        env,
        owner,
        period,
        mint,
        ata,
    }
}

fn retire(fixture: &mut Fixture, amount: u64, retirement_id: u64) {
    let ix = fixture.env.ix_retire(
        &fixture.owner.pubkey(),
        &fixture.period,
        amount,
        retirement_id,
    );
    fixture.env.send(&[ix], &[&fixture.owner]).unwrap();
}

#[test]
fn req_29_30_31_holder_retires_exact_amount_and_records_timestamp() {
    let mut f = issued_fixture(500);
    let retired_at = BASE_TIME + 1_234;
    f.env.set_time(retired_at);

    retire(&mut f, 120, 7);

    let retirement_key = f.env.retirement_pda(&f.mint, &f.owner.pubkey(), 7);
    let retirement: Retirement = f.env.account(&retirement_key);
    assert_eq!(retirement.holder, f.owner.pubkey());
    assert_eq!(retirement.credit_mint, f.mint);
    assert_eq!(retirement.amount, 120);
    assert_eq!(retirement.retired_at, retired_at);

    let ata: TokenAccount = get_spl_account(&f.env.svm, &f.ata).unwrap();
    assert_eq!(ata.amount, 380);
    let mint: Mint = get_spl_account(&f.env.svm, &f.mint).unwrap();
    assert_eq!(mint.supply, 380);

    let period: MonitoringPeriod = f.env.account(&f.period);
    assert_eq!(period.status, verdicred::state::PeriodStatus::Issued);
}

#[test]
fn req_33_zero_amount_rejected() {
    let mut f = issued_fixture(100);
    let retirement_key = f.env.retirement_pda(&f.mint, &f.owner.pubkey(), 0);
    let ix = f.env.ix_retire(&f.owner.pubkey(), &f.period, 0, 0);
    expect_error(f.env.send(&[ix], &[&f.owner]), "ZeroAmount");
    assert!(f.env.svm.get_account(&retirement_key).is_none());

    let ata: TokenAccount = get_spl_account(&f.env.svm, &f.ata).unwrap();
    assert_eq!(ata.amount, 100);
}

#[test]
fn req_32_insufficient_balance_rejected() {
    let mut f = issued_fixture(100);
    let retirement_key = f.env.retirement_pda(&f.mint, &f.owner.pubkey(), 0);
    let ix = f.env.ix_retire(&f.owner.pubkey(), &f.period, 101, 0);
    expect_error(f.env.send(&[ix], &[&f.owner]), "InsufficientBalance");
    assert!(f.env.svm.get_account(&retirement_key).is_none());

    let ata: TokenAccount = get_spl_account(&f.env.svm, &f.ata).unwrap();
    assert_eq!(ata.amount, 100);
}

#[test]
fn req_29_another_wallet_cannot_retire_holder_tokens() {
    let mut f = issued_fixture(100);
    let attacker = Keypair::new();
    f.env.fund(&attacker);

    let ix = f
        .env
        .ix_retire_with_mint(&attacker.pubkey(), &f.period, &f.mint, &f.ata, 10, 0);
    expect_error(f.env.send(&[ix], &[&attacker]), "NotTokenOwner");

    let ata: TokenAccount = get_spl_account(&f.env.svm, &f.ata).unwrap();
    assert_eq!(ata.amount, 100);
    assert_eq!(
        f.env
            .svm
            .get_account(&f.env.retirement_pda(&f.mint, &f.owner.pubkey(), 0))
            .is_none(),
        true
    );
}

#[test]
fn req_45_unrelated_token_mint_rejected() {
    let mut f = issued_fixture(100);

    let foreign_mint = CreateMint::new(&mut f.env.svm, &f.owner)
        .authority(&f.owner.pubkey())
        .decimals(0)
        .token_program_id(&anchor_spl::token_2022::ID)
        .send()
        .unwrap();
    let foreign_ata = CreateAssociatedTokenAccount::new(&mut f.env.svm, &f.owner, &foreign_mint)
        .owner(&f.owner.pubkey())
        .token_program_id(&anchor_spl::token_2022::ID)
        .send()
        .unwrap();

    let ix = f.env.ix_retire_with_mint(
        &f.owner.pubkey(),
        &f.period,
        &foreign_mint,
        &foreign_ata,
        1,
        0,
    );
    expect_error(f.env.send(&[ix], &[&f.owner]), "ConstraintSeeds");

    let mint: Mint = get_spl_account(&f.env.svm, &f.mint).unwrap();
    assert_eq!(mint.supply, 100);
    let ata: TokenAccount = get_spl_account(&f.env.svm, &f.ata).unwrap();
    assert_eq!(ata.amount, 100);
}

#[test]
fn duplicate_retirement_id_rejected_and_record_is_permanent() {
    let mut f = issued_fixture(100);
    retire(&mut f, 10, 0);

    let retirement_key = f.env.retirement_pda(&f.mint, &f.owner.pubkey(), 0);
    let before: Retirement = f.env.account(&retirement_key);

    let ix = f.env.ix_retire(&f.owner.pubkey(), &f.period, 10, 0);
    assert!(f.env.send(&[ix], &[&f.owner]).is_err());

    let after: Retirement = f.env.account(&retirement_key);
    assert_eq!(after.holder, before.holder);
    assert_eq!(after.credit_mint, before.credit_mint);
    assert_eq!(after.amount, before.amount);
    assert_eq!(after.retired_at, before.retired_at);
    assert_eq!(after.bump, before.bump);

    let ata: TokenAccount = get_spl_account(&f.env.svm, &f.ata).unwrap();
    assert_eq!(ata.amount, 90);
    let mint: Mint = get_spl_account(&f.env.svm, &f.mint).unwrap();
    assert_eq!(mint.supply, 90);
}

#[test]
fn req_37_supply_equals_issued_minus_retirements_across_transfers() {
    let mut f = issued_fixture(500);
    let recipient = Keypair::new();
    let recipient_ata = CreateAssociatedTokenAccount::new(&mut f.env.svm, &f.owner, &f.mint)
        .owner(&recipient.pubkey())
        .token_program_id(&anchor_spl::token_2022::ID)
        .send()
        .unwrap();

    Transfer::new(&mut f.env.svm, &f.owner, &f.mint, &recipient_ata, 100)
        .token_program_id(&anchor_spl::token_2022::ID)
        .source(&f.ata)
        .owner(&f.owner)
        .send()
        .unwrap();

    retire(&mut f, 120, 1);

    let mint: Mint = get_spl_account(&f.env.svm, &f.mint).unwrap();
    let owner_ata: TokenAccount = get_spl_account(&f.env.svm, &f.ata).unwrap();
    let recipient_ata: TokenAccount = get_spl_account(&f.env.svm, &recipient_ata).unwrap();

    assert_eq!(mint.supply, 380);
    assert_eq!(owner_ata.amount, 280);
    assert_eq!(recipient_ata.amount, 100);
    assert_eq!(owner_ata.amount + recipient_ata.amount, mint.supply);
}
