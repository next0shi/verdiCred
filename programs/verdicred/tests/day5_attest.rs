mod common;
use anchor_lang::prelude::Pubkey;
use common::flow::*;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::*;

fn period(fx: &Fx) -> MonitoringPeriod {
    fx.env.account(&fx.period)
}

#[test]
fn req_18_revoked_attester_cannot_attest() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    revoke(&mut fx.env, &a.pubkey());
    expect_error(
        attest(&mut fx, &a, H1, QTY, METHOD),
        "NotAuthorizedAttester",
    );
    assert_eq!(period(&fx).status, PeriodStatus::AwaitingAttestation);
}

#[test]
fn req_18_unregistered_wallet_cannot_attest() {
    let mut fx = setup();
    let stranger = Keypair::new();
    fx.env.fund(&stranger);
    assert!(attest(&mut fx, &stranger, H1, QTY, METHOD).is_err());
    assert_eq!(period(&fx).status, PeriodStatus::AwaitingAttestation);
}

#[test]
fn req_57_authorized_but_unassigned_attester_refused() {
    let mut fx = setup();
    let b = new_attester(&mut fx.env);
    expect_error(attest(&mut fx, &b, H1, QTY, METHOD), "NotAssignedAttester");
    assert_eq!(period(&fx).status, PeriodStatus::AwaitingAttestation);
}

#[test]
fn req_58_project_without_assigned_attester_refused() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    let owner2 = Keypair::new();
    let project2 = fx
        .env
        .seed_project(&owner2.pubkey(), 2, METHOD, Pubkey::default());
    fx.env.seed_period(
        &project2,
        0,
        BASE_TIME - 100 * DAY,
        BASE_TIME - DAY,
        PeriodStatus::AwaitingAttestation,
    );
    let ix = fx.env.ix_attest(&a.pubkey(), &project2, 0, H1, QTY, METHOD);
    expect_error(fx.env.send(&[ix], &[&a]), "NoAssignedAttester");
}

#[test]
fn req_20_period_without_evidence_refused() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    let owner = fx.owner.insecure_clone();
    let end0 = BASE_TIME - DAY;
    let ix = fx
        .env
        .ix_register_period(&owner.pubkey(), &fx.project, end0, end0 + 90 * DAY);
    fx.env.send(&[ix], &[&owner]).unwrap(); // period 1, no evidence
    let ix = fx
        .env
        .ix_attest(&a.pubkey(), &fx.project, 1, H1, QTY, METHOD);
    expect_error(fx.env.send(&[ix], &[&a]), "NoEvidenceCommitted");
}

#[test]
fn req_21_wrong_evidence_hash_refused() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    expect_error(attest(&mut fx, &a, H2, QTY, METHOD), "EvidenceHashMismatch");
    assert_eq!(period(&fx).status, PeriodStatus::AwaitingAttestation);
}

#[test]
fn req_47_wrong_quantity_refused() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    expect_error(
        attest(&mut fx, &a, H1, QTY + 100, METHOD),
        "QuantityMismatch",
    );
    assert_eq!(period(&fx).status, PeriodStatus::AwaitingAttestation);
}

#[test]
fn req_60_wrong_methodology_refused() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    expect_error(
        attest(&mut fx, &a, H1, QTY, METHOD + 1),
        "MethodologyMismatch",
    );
    assert_eq!(period(&fx).status, PeriodStatus::AwaitingAttestation);
}

#[test]
fn req_23_attestation_is_recorded() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    let p = period(&fx);
    assert_eq!(p.status, PeriodStatus::Attested);
    assert_eq!(p.approved_quantity, QTY);
    assert_eq!(p.attester, a.pubkey());
    assert_eq!(p.attested_at, BASE_TIME);
}

#[test]
fn req_22_second_attestation_by_authorized_attester_refused() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    fx.env.set_time(BASE_TIME + DAY);
    expect_error(attest(&mut fx, &a, H1, QTY, METHOD), "AlreadyAttested");
    assert_eq!(period(&fx).attested_at, BASE_TIME); // first attestation stands
}

#[test]
fn req_22_reattestation_allowed_after_revocation() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    revoke(&mut fx.env, &a.pubkey());
    let b = new_attester(&mut fx.env);
    assign(&mut fx.env, &fx.project, &b.pubkey()).unwrap();
    fx.env.set_time(BASE_TIME + DAY);
    attest(&mut fx, &b, H1, QTY, METHOD).unwrap();
    let p = period(&fx);
    assert_eq!(p.attester, b.pubkey());
    assert_eq!(p.attested_at, BASE_TIME + DAY);
}

#[test]
fn req_22_reattestation_without_previous_attester_account_refused() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    revoke(&mut fx.env, &a.pubkey());
    let b = new_attester(&mut fx.env);
    assign(&mut fx.env, &fx.project, &b.pubkey()).unwrap();
    let ix = fx
        .env
        .ix_attest_with(&b.pubkey(), &fx.project, 0, H1, QTY, METHOD, None);
    expect_error(fx.env.send(&[ix], &[&b]), "AlreadyAttested");
    assert_eq!(period(&fx).attester, a.pubkey());
}

#[test]
fn r1_owner_replaces_evidence_before_attestation_lands() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    // The Attester reviewed H1. The owner swaps in H2 before the attestation lands.
    commit(&mut fx, H2, QTY).unwrap();
    expect_error(attest(&mut fx, &a, H1, QTY, METHOD), "EvidenceHashMismatch");
    let p = period(&fx);
    assert_eq!(p.status, PeriodStatus::AwaitingAttestation);
    assert_eq!(p.evidence_hash, H2);
}
