mod common;
use anchor_lang::prelude::Pubkey;
use common::flow::{CID, H2};
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::*;

/// Returns (env, owner, project, period, attester_record).
/// Period 0 is already attested by the assigned Attester. `authorized` is that Attester's status.
fn attested_setup(authorized: bool) -> (Env, Keypair, Pubkey, Pubkey, Pubkey) {
    let mut env = Env::new();
    let owner = Keypair::new();
    env.fund(&owner);
    let attester = Keypair::new();
    let project = env.seed_project(&owner.pubkey(), 1, 7, attester.pubkey());
    let period = env.seed_attested_period(&project, 0, &attester.pubkey(), 500);
    let attester_record = env.seed_attester(&attester.pubkey(), authorized);
    (env, owner, project, period, attester_record)
}

fn commit_with(
    env: &mut Env,
    owner: &Keypair,
    project: &Pubkey,
    previous_attester: Option<Pubkey>,
) -> SendResult {
    let ix =
        env.ix_commit_evidence_with(&owner.pubkey(), project, 0, H2, CID, 600, previous_attester);
    env.send(&[ix], &[owner])
}

#[test]
fn req_17_attested_by_authorized_attester_refuses_new_commit() {
    let (mut env, owner, project, period, attester_record) = attested_setup(true);
    let before: MonitoringPeriod = env.account(&period);
    expect_error(
        commit_with(&mut env, &owner, &project, Some(attester_record)),
        "PeriodAlreadyAttested",
    );
    let after: MonitoringPeriod = env.account(&period);
    assert_eq!(after.status, PeriodStatus::Attested);
    assert_eq!(after.evidence_hash, before.evidence_hash);
    assert_eq!(after.revision, before.revision);
}

#[test]
fn req_17_attested_period_without_attester_record_refused() {
    let (mut env, owner, project, period, _attester_record) = attested_setup(false);
    expect_error(
        commit_with(&mut env, &owner, &project, None),
        "PeriodAlreadyAttested",
    );
    let after: MonitoringPeriod = env.account(&period);
    assert_eq!(after.status, PeriodStatus::Attested);
}

#[test]
fn req_17_wrong_attester_record_refused() {
    let (mut env, owner, project, period, _attester_record) = attested_setup(false);
    let other = Keypair::new();
    let other_record = env.seed_attester(&other.pubkey(), false);
    // Anchor rejects the wrong record at its seeds constraint, before the handler runs
    expect_error(
        commit_with(&mut env, &owner, &project, Some(other_record)),
        "ConstraintSeeds",
    );
    let after: MonitoringPeriod = env.account(&period);
    assert_eq!(after.status, PeriodStatus::Attested);
}

#[test]
fn req_51_commit_after_attester_revoked_resets_to_awaiting_attestation() {
    let (mut env, owner, project, period, attester_record) = attested_setup(false);
    let before: MonitoringPeriod = env.account(&period);
    commit_with(&mut env, &owner, &project, Some(attester_record)).unwrap();
    let after: MonitoringPeriod = env.account(&period);
    assert_eq!(after.status, PeriodStatus::AwaitingAttestation);
    assert_eq!(after.evidence_hash, H2);
    assert_eq!(after.ipfs_cid, CID);
    assert_eq!(after.proposed_quantity, 600);
    assert_eq!(after.revision, before.revision + 1);
    assert_eq!(after.approved_quantity, 0);
    assert_eq!(after.attester, Pubkey::default());
    assert_eq!(after.attested_at, 0);
}

#[test]
fn req_50_issued_period_refuses_new_commit() {
    let (mut env, owner, project, period, attester_record) = attested_setup(false);
    let mut p: MonitoringPeriod = env.account(&period);
    p.status = PeriodStatus::Issued;
    env.put_account(&period, &p);
    expect_error(
        commit_with(&mut env, &owner, &project, Some(attester_record)),
        "PeriodAlreadyIssued",
    );
    let after: MonitoringPeriod = env.account(&period);
    assert_eq!(after.status, PeriodStatus::Issued);
    assert_eq!(after.evidence_hash, p.evidence_hash);
}
