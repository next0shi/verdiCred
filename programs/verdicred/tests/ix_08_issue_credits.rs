mod common;

use common::*;
use litesvm_token::{
    get_spl_account,
    spl_token::state::{Account as TokenAccount, Mint},
};
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::{MonitoringPeriod, PeriodStatus};

struct Fixture {
    env: Env,
    owner: Keypair,
    attester: Keypair,
    project: anchor_lang::prelude::Pubkey,
    period: anchor_lang::prelude::Pubkey,
    mint: anchor_lang::prelude::Pubkey,
    ata: anchor_lang::prelude::Pubkey,
}

fn attested_fixture(quantity: u64) -> Fixture {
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
    Fixture {
        env,
        owner,
        attester,
        project,
        period,
        mint,
        ata,
    }
}

fn issue(fixture: &mut Fixture) {
    let ix = fixture
        .env
        .ix_issue(&fixture.owner.pubkey(), &fixture.period);
    fixture.env.send(&[ix], &[&fixture.owner]).unwrap();
}

#[test]
fn req_24_non_owner_cannot_issue() {
    let mut f = attested_fixture(100);
    let intruder = Keypair::new();
    f.env.fund(&intruder);
    let ix = f.env.ix_issue(&intruder.pubkey(), &f.period);
    assert!(f.env.send(&[ix], &[&intruder]).is_err());
    assert!(f.env.svm.get_account(&f.mint).is_none());
    assert_eq!(
        f.env.account::<MonitoringPeriod>(&f.period).status,
        PeriodStatus::Attested
    );
    assert_eq!(
        f.project,
        f.env.account::<MonitoringPeriod>(&f.period).project
    );
}

#[test]
fn req_25_34_unattested_period_cannot_be_issued() {
    let mut env = Env::new();
    let owner = Keypair::new();
    let attester = Keypair::new();
    env.fund(&owner);
    env.seed_config();
    env.seed_attester(&attester.pubkey(), true);
    let project = env.seed_project(&owner.pubkey(), 1, 7, attester.pubkey());
    let period = env.seed_period(
        &project,
        0,
        BASE_TIME - 90 * 86_400,
        BASE_TIME - 1,
        PeriodStatus::AwaitingAttestation,
    );
    let mint = env.credit_mint_pda(&period);
    let ix = env.ix_issue(&owner.pubkey(), &period);
    expect_error(env.send(&[ix], &[&owner]), "PeriodNotAttested");
    assert!(env.svm.get_account(&mint).is_none());
}

#[test]
fn req_26_and_35_duplicate_issuance_rejected_without_extra_supply() {
    let mut f = attested_fixture(100);
    issue(&mut f);
    let ix = f.env.ix_issue(&f.owner.pubkey(), &f.period);
    expect_error(f.env.send(&[ix], &[&f.owner]), "PeriodAlreadyIssued");
    let mint: Mint = get_spl_account(&f.env.svm, &f.mint).unwrap();
    assert_eq!(mint.supply, 100);
}

#[test]
fn req_27_mints_exact_approved_quantity_with_zero_decimals_and_no_freeze() {
    let mut f = attested_fixture(500);
    issue(&mut f);

    let mint: Mint = get_spl_account(&f.env.svm, &f.mint).unwrap();
    assert_eq!(mint.supply, 500);
    assert_eq!(mint.decimals, 0);
    assert!(mint.mint_authority.is_none());
    assert!(mint.freeze_authority.is_none());

    let ata: TokenAccount = get_spl_account(&f.env.svm, &f.ata).unwrap();
    assert_eq!(ata.amount, 500);
    assert_eq!(ata.mint, f.mint);
    assert_eq!(ata.owner, f.owner.pubkey());
    assert_eq!(
        f.env.svm.get_account(&f.mint).unwrap().owner,
        anchor_spl::token_2022::ID
    );
}

#[test]
fn req_28_period_status_becomes_issued() {
    let mut f = attested_fixture(10);
    issue(&mut f);
    let period: MonitoringPeriod = f.env.account(&f.period);
    assert_eq!(period.status, PeriodStatus::Issued);
    assert_eq!(period.approved_quantity, 10);
    assert_eq!(period.attester, f.attester.pubkey());
}

#[test]
fn req_38_revoked_attester_cannot_authorize_issuance() {
    let mut f = attested_fixture(100);
    f.env.seed_attester(&f.attester.pubkey(), false);
    let ix = f.env.ix_issue(&f.owner.pubkey(), &f.period);
    expect_error(f.env.send(&[ix], &[&f.owner]), "AttesterNoLongerAuthorized");
    assert!(f.env.svm.get_account(&f.mint).is_none());
    assert_eq!(
        f.env.account::<MonitoringPeriod>(&f.period).status,
        PeriodStatus::Attested
    );
}
