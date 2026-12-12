mod common;
use anchor_lang::prelude::Pubkey;
use common::flow::*;
use common::*;
use litesvm_token::MintTo;
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::*;

const TOKEN_2022: &str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";

fn mint_of(fx: &Fx) -> Pubkey {
    fx.env.credit_mint_pda(&fx.period)
}

fn period(fx: &Fx) -> MonitoringPeriod {
    fx.env.account(&fx.period)
}

#[test]
fn req_24_non_owner_cannot_issue() {
    let mut fx = attested();
    let intruder = Keypair::new();
    fx.env.fund(&intruder);
    let ix = fx.env.ix_issue_for(&intruder.pubkey(), &fx.project, 0);
    expect_error(fx.env.send(&[ix], &[&intruder]), "NotProjectOwner");
    assert!(fx.env.svm.get_account(&mint_of(&fx)).is_none());
}

#[test]
fn req_25_unattested_period_cannot_issue() {
    let mut fx = setup(); // committed, not attested
    expect_error(issue(&mut fx), "PeriodNotAttested");
    assert!(fx.env.svm.get_account(&mint_of(&fx)).is_none());
}

#[test]
fn req_27_issue_mints_approved_quantity_to_owner() {
    let mut fx = attested();
    let owner = fx.owner.pubkey();
    issue(&mut fx).unwrap();

    let mint = mint_of(&fx);
    let ata = fx.env.credit_ata(&owner, &mint);
    assert_eq!(fx.env.token_amount(&ata), QTY);
    assert_eq!(fx.env.mint_supply(&mint), QTY);
    assert_eq!(fx.env.mint_decimals(&mint), 0);
    assert!(!fx.env.freeze_authority_is_set(&mint));
    assert_eq!(
        fx.env.svm.get_account(&mint).unwrap().owner.to_string(),
        TOKEN_2022
    );
}

#[test]
fn req_28_issue_marks_period_issued() {
    let mut fx = attested();
    issue(&mut fx).unwrap();
    assert_eq!(period(&fx).status, PeriodStatus::Issued);
}

#[test]
fn req_26_second_issue_refused() {
    let mut fx = attested();
    let owner = fx.owner.pubkey();
    issue(&mut fx).unwrap();

    // The refusal comes from creating the mint a second time ("already in use"),
    // the same way REQ-06, 42 and 43 are refused. The status check is a second guard.
    let failed = issue(&mut fx).expect_err("second issuance must be refused");
    assert!(
        failed
            .meta
            .logs
            .iter()
            .any(|l| l.contains("already in use") || l.contains("PeriodAlreadyIssued")),
        "unexpected refusal: {:#?}",
        failed.meta.logs
    );

    let mint = mint_of(&fx);
    assert_eq!(fx.env.mint_supply(&mint), QTY);
    assert_eq!(fx.env.token_amount(&fx.env.credit_ata(&owner, &mint)), QTY);
}

#[test]
fn issuance_leaves_nobody_able_to_mint_more() {
    let mut fx = attested();
    let owner = fx.owner.insecure_clone();
    issue(&mut fx).unwrap();
    let mint = mint_of(&fx);
    let ata = fx.env.credit_ata(&owner.pubkey(), &mint);
    assert!(!fx.env.mint_authority_is_set(&mint));
    // Even the owner cannot mint, because the mint has no authority left
    fx.env.svm.expire_blockhash();
    assert!(MintTo::new(&mut fx.env.svm, &owner, &mint, &ata, 1)
        .owner(&owner)
        .send()
        .is_err());
    assert_eq!(fx.env.mint_supply(&mint), QTY);
}

#[test]
fn req_38_revoked_attester_cannot_issue() {
    let mut fx = attested();
    let a = fx.a.pubkey();
    revoke(&mut fx.env, &a);
    expect_error(issue(&mut fx), "AttesterNoLongerAuthorized");
    assert!(fx.env.svm.get_account(&mint_of(&fx)).is_none());
    assert_eq!(period(&fx).status, PeriodStatus::Attested);
}

#[test]
fn req_38_omitting_the_attester_record_is_refused() {
    let mut fx = attested();
    let owner = fx.owner.insecure_clone();
    let ix = fx
        .env
        .ix_issue_for_with(&owner.pubkey(), &fx.project, 0, None);
    expect_error(fx.env.send(&[ix], &[&owner]), "AttesterNoLongerAuthorized");
    assert!(fx.env.svm.get_account(&mint_of(&fx)).is_none());
}

#[test]
fn req_39_attestation_after_issuance_refused() {
    let mut fx = attested();
    let a = fx.a.insecure_clone();
    issue(&mut fx).unwrap();
    expect_error(attest(&mut fx, &a, H1, QTY, METHOD), "PeriodAlreadyIssued");
    assert_eq!(period(&fx).status, PeriodStatus::Issued);
}

#[test]
fn req_50_commit_after_issuance_refused() {
    let mut fx = attested();
    issue(&mut fx).unwrap();
    expect_error(commit(&mut fx, H2, QTY), "PeriodAlreadyIssued");
    assert_eq!(period(&fx).evidence_hash, H1);
}

#[test]
fn req_51_issuance_refused_until_the_new_attester_attests() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    let owner = fx.owner.pubkey();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    revoke(&mut fx.env, &a.pubkey());
    commit(&mut fx, H2, QTY).unwrap(); // owner replaces evidence (REQ-51)

    expect_error(issue(&mut fx), "PeriodNotAttested");

    let b = new_attester(&mut fx.env);
    assign(&mut fx.env, &fx.project, &b.pubkey()).unwrap();
    attest(&mut fx, &b, H2, QTY, METHOD).unwrap();
    issue(&mut fx).unwrap();

    let mint = mint_of(&fx);
    assert_eq!(fx.env.token_amount(&fx.env.credit_ata(&owner, &mint)), QTY);
}
