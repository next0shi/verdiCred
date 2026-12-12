#![allow(clippy::result_large_err)]

mod common;
use anchor_lang::prelude::Pubkey;
use common::evidence::events;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::instructions::commit_evidence::EvidenceReplaced;
use verdicred::state::*;

const DAY: i64 = 86_400;
const H1: [u8; 32] = [1u8; 32];
const H2: [u8; 32] = [2u8; 32];
const CID: &str = "bafybeigdyrzt5sfp7udm7hu76uh7y26nf3efuylqabf3oclgtqy55fbzdi";

/// Owner with project 1 and one period that ends `end_offset` seconds from BASE_TIME.
fn setup(end_offset: i64) -> (Env, Keypair, Pubkey, Pubkey) {
    let mut env = Env::new();
    let owner = Keypair::new();
    env.fund(&owner);
    let ix = env.ix_register_project(&owner.pubkey(), 1, 7);
    env.send(&[ix], &[&owner]).unwrap();
    let project = env.project_pda(&owner.pubkey(), 1);
    let end = BASE_TIME + end_offset;
    let ix = env.ix_register_period(&owner.pubkey(), &project, end - 90 * DAY, end);
    env.send(&[ix], &[&owner]).unwrap();
    let period = env.period_pda(&project, 0);
    (env, owner, project, period)
}

fn commit(
    env: &mut Env,
    owner: &Keypair,
    project: &Pubkey,
    hash: [u8; 32],
    cid: &str,
    qty: u64,
) -> SendResult {
    let ix = env.ix_commit_evidence(&owner.pubkey(), project, 0, hash, cid, qty);
    env.send(&[ix], &[owner])
}

#[test]
fn req_11_non_owner_cannot_commit() {
    let (mut env, _owner, project, period) = setup(-DAY);
    let intruder = Keypair::new();
    env.fund(&intruder);
    let ix = env.ix_commit_evidence(&intruder.pubkey(), &project, 0, H1, CID, 500);
    expect_error(env.send(&[ix], &[&intruder]), "NotProjectOwner");
    let p: MonitoringPeriod = env.account(&period);
    assert_eq!(p.status, PeriodStatus::AwaitingEvidence);
}

#[test]
fn req_12_commit_before_period_end_refused() {
    let (mut env, owner, project, period) = setup(DAY); // ends tomorrow
    expect_error(
        commit(&mut env, &owner, &project, H1, CID, 500),
        "PeriodNotEnded",
    );
    let p: MonitoringPeriod = env.account(&period);
    assert_eq!(p.status, PeriodStatus::AwaitingEvidence);
}

#[test]
fn req_12_commit_exactly_at_period_end_allowed() {
    let (mut env, owner, project, period) = setup(DAY);
    env.set_time(BASE_TIME + DAY);
    commit(&mut env, &owner, &project, H1, CID, 500).unwrap();
    let p: MonitoringPeriod = env.account(&period);
    assert_eq!(p.status, PeriodStatus::AwaitingAttestation);
}

#[test]
fn req_13_zero_quantity_refused() {
    let (mut env, owner, project, _period) = setup(-DAY);
    expect_error(
        commit(&mut env, &owner, &project, H1, CID, 0),
        "ZeroQuantity",
    );
}

#[test]
fn req_48_empty_cid_refused() {
    let (mut env, owner, project, _period) = setup(-DAY);
    expect_error(commit(&mut env, &owner, &project, H1, "", 500), "EmptyCid");
}

#[test]
fn req_49_cid_longer_than_64_refused() {
    let (mut env, owner, project, _period) = setup(-DAY);
    let long = "a".repeat(65);
    expect_error(
        commit(&mut env, &owner, &project, H1, &long, 500),
        "CidTooLong",
    );
}

#[test]
fn req_49_cid_of_exactly_64_allowed() {
    let (mut env, owner, project, period) = setup(-DAY);
    let max = "a".repeat(64);
    commit(&mut env, &owner, &project, H1, &max, 500).unwrap();
    let p: MonitoringPeriod = env.account(&period);
    assert_eq!(p.ipfs_cid, max);
}

#[test]
fn req_14_commit_records_commitment() {
    let (mut env, owner, project, period) = setup(-DAY);
    commit(&mut env, &owner, &project, H1, CID, 500).unwrap();
    let p: MonitoringPeriod = env.account(&period);
    assert_eq!(p.evidence_hash, H1);
    assert_eq!(p.ipfs_cid, CID);
    assert_eq!(p.proposed_quantity, 500);
    assert_eq!(p.status, PeriodStatus::AwaitingAttestation);
}

#[test]
fn req_15_second_commit_replaces_first() {
    let (mut env, owner, project, period) = setup(-DAY);
    commit(&mut env, &owner, &project, H1, CID, 500).unwrap();
    commit(&mut env, &owner, &project, H2, CID, 600).unwrap();
    let p: MonitoringPeriod = env.account(&period);
    assert_eq!(p.evidence_hash, H2);
    assert_eq!(p.proposed_quantity, 600);
}

#[test]
fn req_16_replacement_increases_revision() {
    let (mut env, owner, project, period) = setup(-DAY);
    commit(&mut env, &owner, &project, H1, CID, 500).unwrap();
    let p: MonitoringPeriod = env.account(&period);
    assert_eq!(p.revision, 1);
    commit(&mut env, &owner, &project, H2, CID, 500).unwrap();
    let p: MonitoringPeriod = env.account(&period);
    assert_eq!(p.revision, 2);
}

#[test]
fn req_46_replacement_publishes_replaced_hash() {
    let (mut env, owner, project, period) = setup(-DAY);

    let first = commit(&mut env, &owner, &project, H1, CID, 500).unwrap();
    assert!(events::<EvidenceReplaced>(&first.logs).is_empty()); // first commit replaces nothing

    let second = commit(&mut env, &owner, &project, H2, CID, 500).unwrap();
    let found = events::<EvidenceReplaced>(&second.logs);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].replaced_hash, H1);
    assert_eq!(found[0].new_hash, H2);
    assert_eq!(found[0].revision, 2);
    assert_eq!(found[0].period, period);
}

// /// Owner, project and an attested period (index 0), with the attester's authorization set by `authorized`.
// fn attested_setup(authorized: bool) -> (Env, Keypair, Pubkey, Pubkey, Pubkey) {
//     let mut env = Env::new();
//     let owner = Keypair::new();
//     env.fund(&owner);
//     let attester = Keypair::new();
//     let project = env.seed_project(&owner.pubkey(), 1, 7, attester.pubkey());
//     let period = env.seed_attested_period(&project, 0, &attester.pubkey(), 500);
//     let attester_record = env.seed_attester(&attester.pubkey(), authorized);
//     (env, owner, project, period, attester_record)
// }
//
// fn commit_with(
//     env: &mut Env,
//     owner: &Keypair,
//     project: &Pubkey,
//     previous_attester: Option<Pubkey>,
// ) -> SendResult {
//     let ix = env.ix_commit_evidence_with(&owner.pubkey(), project, 0, H2, CID, 600, previous_attester);
//     env.send(&[ix], &[owner])
// }
//
// #[test]
// fn req_17_attested_by_authorized_attester_refuses_new_commit() {
//     let (mut env, owner, project, period, attester_record) = attested_setup(true);
//     let before: MonitoringPeriod = env.account(&period);
//     expect_error(commit_with(&mut env, &owner, &project, Some(attester_record)), "PeriodAlreadyAttested");
//     let after: MonitoringPeriod = env.account(&period);
//     assert_eq!(after.status, PeriodStatus::Attested);
//     assert_eq!(after.evidence_hash, before.evidence_hash);
//     assert_eq!(after.revision, before.revision);
// }
//
// #[test]
// fn req_17_attested_period_without_attester_record_refused() {
//     let (mut env, owner, project, period, _attester_record) = attested_setup(false);
//     expect_error(commit_with(&mut env, &owner, &project, None), "PeriodAlreadyAttested");
//     let after: MonitoringPeriod = env.account(&period);
//     assert_eq!(after.status, PeriodStatus::Attested);
// }
//
// #[test]
// fn req_17_wrong_attester_record_refused() {
//     let (mut env, owner, project, period, _attester_record) = attested_setup(false);
//     let other = Keypair::new();
//     let other_record = env.seed_attester(&other.pubkey(), false);
//     expect_error(commit_with(&mut env, &owner, &project, Some(other_record)), "PeriodAlreadyAttested");
//     let after: MonitoringPeriod = env.account(&period);
//     assert_eq!(after.status, PeriodStatus::Attested);
// }
//
// #[test]
// fn req_51_commit_after_attester_revoked_resets_to_awaiting_attestation() {
//     let (mut env, owner, project, period, attester_record) = attested_setup(false);
//     let before: MonitoringPeriod = env.account(&period);
//     commit_with(&mut env, &owner, &project, Some(attester_record)).unwrap();
//     let after: MonitoringPeriod = env.account(&period);
//     assert_eq!(after.status, PeriodStatus::AwaitingAttestation);
//     assert_eq!(after.evidence_hash, H2);
//     assert_eq!(after.proposed_quantity, 600);
//     assert_eq!(after.revision, before.revision + 1);
//     assert_eq!(after.approved_quantity, 0);
//     assert_eq!(after.attester, Pubkey::default());
// }
//
// #[test]
// fn req_50_issued_period_refuses_new_commit() {
//     let (mut env, owner, project, period, attester_record) = attested_setup(false);
//     let mut p: MonitoringPeriod = env.account(&period);
//     p.status = PeriodStatus::Issued;
//     env.put_account(&period, &p);
//     expect_error(commit_with(&mut env, &owner, &project, Some(attester_record)), "PeriodAlreadyIssued");
//     let after: MonitoringPeriod = env.account(&period);
//     assert_eq!(after.status, PeriodStatus::Issued);
// }
