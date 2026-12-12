#![allow(clippy::result_large_err)]

mod common;
use crate::evidence::events;
use anchor_lang::prelude::Pubkey;
use common::flow::*;
use common::*;
use solana_signer::Signer;
use verdicred::{commit_evidence::EvidenceReplaced, state::*};

#[test]
fn req_17_commit_after_attestation_by_authorized_attester_refused() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    expect_error(commit(&mut fx, H2, QTY), "PeriodAlreadyAttested");
    let p: MonitoringPeriod = fx.env.account(&fx.period);
    assert_eq!(p.evidence_hash, H1);
    assert_eq!(p.status, PeriodStatus::Attested);
}

#[test]
fn req_17_omitting_the_attester_record_is_refused() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    revoke(&mut fx.env, &a.pubkey());
    let owner = fx.owner.insecure_clone();
    let ix = fx
        .env
        .ix_commit_evidence_with(&owner.pubkey(), &fx.project, 0, H2, CID, QTY, None);
    expect_error(fx.env.send(&[ix], &[&owner]), "PeriodAlreadyAttested");
}

#[test]
fn req_51_commit_after_attester_revoked_resets_attestation() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    revoke(&mut fx.env, &a.pubkey());

    let res = commit(&mut fx, H2, QTY).unwrap();

    let p: MonitoringPeriod = fx.env.account(&fx.period);
    assert_eq!(p.status, PeriodStatus::AwaitingAttestation);
    assert_eq!(p.evidence_hash, H2);
    assert_eq!(p.approved_quantity, 0);
    assert_eq!(p.attester, Pubkey::default());
    assert_eq!(p.revision, 2);

    // The replaced hash is published, as for any replacement (REQ-46)
    let found = events::<EvidenceReplaced>(&res.logs);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].replaced_hash, H1);

    // The newly assigned Attester must approve the new evidence
    let b = new_attester(&mut fx.env);
    assign(&mut fx.env, &fx.project, &b.pubkey()).unwrap();
    expect_error(attest(&mut fx, &b, H1, QTY, METHOD), "EvidenceHashMismatch");
    attest(&mut fx, &b, H2, QTY, METHOD).unwrap();
    let p: MonitoringPeriod = fx.env.account(&fx.period);
    assert_eq!(p.status, PeriodStatus::Attested);
    assert_eq!(p.attester, b.pubkey());
}
