mod common;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::*;

const T0: i64 = 1_700_000_000;
const DAY: i64 = 86_400;

/// Env plus a funded owner with project 1 (methodology 7) already registered.
fn setup() -> (Env, Keypair, anchor_lang::prelude::Pubkey) {
    let mut env = Env::new();
    let owner = Keypair::new();
    env.fund(&owner);
    let ix = env.ix_register_project(&owner.pubkey(), 1, 7);
    env.send(&[ix], &[&owner]).unwrap();
    let project = env.project_pda(&owner.pubkey(), 1);
    (env, owner, project)
}

fn register_period(
    env: &mut Env,
    owner: &Keypair,
    project: &anchor_lang::prelude::Pubkey,
    start: i64,
    end: i64,
) {
    let ix = env.ix_register_period(&owner.pubkey(), project, start, end);
    env.send(&[ix], &[owner]).unwrap();
}

#[test]
fn req_05_register_project_records_owner() {
    let (env, owner, project) = setup();
    let p: Project = env.account(&project);
    assert_eq!(p.owner, owner.pubkey());
    assert_eq!(p.project_id, 1);
    assert_eq!(p.period_count, 0);
}

#[test]
fn req_59_register_project_records_methodology() {
    let (env, _owner, project) = setup();
    let p: Project = env.account(&project);
    assert_eq!(p.methodology_id, 7);
}

#[test]
fn req_06_same_project_id_twice_refused() {
    let (mut env, owner, project) = setup();
    let ix = env.ix_register_project(&owner.pubkey(), 1, 9);
    assert!(env.send(&[ix], &[&owner]).is_err());
    let p: Project = env.account(&project);
    assert_eq!(p.methodology_id, 7); // first registration untouched
}

#[test]
fn req_08_register_period_awaiting_evidence() {
    let (mut env, owner, project) = setup();
    register_period(&mut env, &owner, &project, T0, T0 + 90 * DAY);
    let period: MonitoringPeriod = env.account(&env.period_pda(&project, 0));
    assert_eq!(period.status, PeriodStatus::AwaitingEvidence);
    assert_eq!(period.index, 0);
    assert_eq!(period.start, T0);
    assert_eq!(period.end, T0 + 90 * DAY);
    let p: Project = env.account(&project);
    assert_eq!(p.period_count, 1);
}

#[test]
fn req_07_non_owner_cannot_register_period() {
    let (mut env, _owner, project) = setup();
    let intruder = Keypair::new();
    env.fund(&intruder);
    let ix = env.ix_register_period(&intruder.pubkey(), &project, T0, T0 + DAY);
    expect_error(env.send(&[ix], &[&intruder]), "NotProjectOwner");
    let p: Project = env.account(&project);
    assert_eq!(p.period_count, 0);
}

#[test]
fn req_09_end_not_after_start_refused() {
    let (mut env, owner, project) = setup();
    let ix = env.ix_register_period(&owner.pubkey(), &project, T0, T0); // end == start
    expect_error(env.send(&[ix], &[&owner]), "InvalidPeriodRange");
    let ix = env.ix_register_period(&owner.pubkey(), &project, T0, T0 - DAY); // end < start
    expect_error(env.send(&[ix], &[&owner]), "InvalidPeriodRange");
}

#[test]
fn req_10_period_starting_before_latest_end_refused() {
    let (mut env, owner, project) = setup();
    register_period(&mut env, &owner, &project, T0, T0 + 90 * DAY);
    let ix = env.ix_register_period(&owner.pubkey(), &project, T0 + 75 * DAY, T0 + 180 * DAY);
    expect_error(env.send(&[ix], &[&owner]), "PeriodStartsBeforeLatestEnd");
    let p: Project = env.account(&project);
    assert_eq!(p.period_count, 1);
}

#[test]
fn req_10_period_starting_exactly_at_previous_end_allowed() {
    let (mut env, owner, project) = setup();
    register_period(&mut env, &owner, &project, T0, T0 + 90 * DAY);
    register_period(&mut env, &owner, &project, T0 + 90 * DAY, T0 + 180 * DAY);
    let p: Project = env.account(&project);
    assert_eq!(p.period_count, 2);
    assert_eq!(p.last_period_end, T0 + 180 * DAY);
}
