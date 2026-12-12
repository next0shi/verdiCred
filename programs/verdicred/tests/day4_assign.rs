#![allow(clippy::result_large_err)]

mod common;
use anchor_lang::prelude::Pubkey;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::*;

/// Registry initialized, owner funded, project 1 registered.
fn setup() -> (Env, Keypair, Pubkey) {
    let mut env = Env::new();
    let ix = env.ix_initialize(&env.admin.pubkey());
    env.send_as_admin(&[ix]).unwrap();
    let owner = Keypair::new();
    env.fund(&owner);
    let ix = env.ix_register_project(&owner.pubkey(), 1, 7);
    env.send(&[ix], &[&owner]).unwrap();
    let project = env.project_pda(&owner.pubkey(), 1);
    (env, owner, project)
}

fn authorize(env: &mut Env, wallet: &Pubkey) {
    let ix = env.ix_authorize(&env.admin.pubkey(), wallet);
    env.send_as_admin(&[ix]).unwrap();
}

fn revoke(env: &mut Env, wallet: &Pubkey) {
    let ix = env.ix_revoke(&env.admin.pubkey(), wallet);
    env.send_as_admin(&[ix]).unwrap();
}

fn assign(env: &mut Env, project: &Pubkey, wallet: &Pubkey) -> SendResult {
    let ix = env.ix_assign(&env.admin.pubkey(), project, wallet);
    env.send_as_admin(&[ix])
}

#[test]
fn req_52_non_admin_cannot_assign() {
    let (mut env, _owner, project) = setup();
    let a = Keypair::new();
    let intruder = Keypair::new();
    env.fund(&intruder);
    authorize(&mut env, &a.pubkey());
    let ix = env.ix_assign(&intruder.pubkey(), &project, &a.pubkey());
    expect_error(env.send(&[ix], &[&intruder]), "NotAdmin");
    let p: Project = env.account(&project);
    assert_eq!(p.assigned_attester, Pubkey::default());
}

#[test]
fn req_53_admin_assigns_authorized_attester() {
    let (mut env, _owner, project) = setup();
    let a = Keypair::new();
    authorize(&mut env, &a.pubkey());
    assign(&mut env, &project, &a.pubkey()).unwrap();
    let p: Project = env.account(&project);
    assert_eq!(p.assigned_attester, a.pubkey());
}

#[test]
fn req_54_cannot_assign_a_revoked_attester() {
    let (mut env, _owner, project) = setup();
    let a = Keypair::new();
    authorize(&mut env, &a.pubkey());
    revoke(&mut env, &a.pubkey());
    expect_error(
        assign(&mut env, &project, &a.pubkey()),
        "AttesterNotAuthorized",
    );
    let p: Project = env.account(&project);
    assert_eq!(p.assigned_attester, Pubkey::default());
}

#[test]
fn req_55_cannot_assign_the_project_owner() {
    let (mut env, owner, project) = setup();
    authorize(&mut env, &owner.pubkey()); // owner is also an authorized Attester
    expect_error(
        assign(&mut env, &project, &owner.pubkey()),
        "AttesterIsProjectOwner",
    );
    let p: Project = env.account(&project);
    assert_eq!(p.assigned_attester, Pubkey::default());
}

#[test]
fn req_56_cannot_replace_a_still_authorized_attester() {
    let (mut env, _owner, project) = setup();
    let a = Keypair::new();
    let b = Keypair::new();
    authorize(&mut env, &a.pubkey());
    authorize(&mut env, &b.pubkey());
    assign(&mut env, &project, &a.pubkey()).unwrap();
    expect_error(
        assign(&mut env, &project, &b.pubkey()),
        "AssignedAttesterStillAuthorized",
    );
    let p: Project = env.account(&project);
    assert_eq!(p.assigned_attester, a.pubkey());
}

#[test]
fn req_56_omitting_the_current_attester_account_is_refused() {
    let (mut env, _owner, project) = setup();
    let a = Keypair::new();
    let b = Keypair::new();
    authorize(&mut env, &a.pubkey());
    authorize(&mut env, &b.pubkey());
    assign(&mut env, &project, &a.pubkey()).unwrap();
    let ix = env.ix_assign_with(&env.admin.pubkey(), &project, &b.pubkey(), None);
    expect_error(env.send_as_admin(&[ix]), "AssignedAttesterStillAuthorized");
}

#[test]
fn req_56_replacement_allowed_after_revocation() {
    let (mut env, _owner, project) = setup();
    let a = Keypair::new();
    let b = Keypair::new();
    authorize(&mut env, &a.pubkey());
    authorize(&mut env, &b.pubkey());
    assign(&mut env, &project, &a.pubkey()).unwrap();
    revoke(&mut env, &a.pubkey());
    assign(&mut env, &project, &b.pubkey()).unwrap();
    let p: Project = env.account(&project);
    assert_eq!(p.assigned_attester, b.pubkey());
}
