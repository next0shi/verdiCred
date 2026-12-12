mod common;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::{Attester, Config};

fn setup() -> Env {
    let mut env = Env::new();
    let ix = env.ix_initialize(&env.admin.pubkey());
    env.send_as_admin(&[ix]).unwrap();
    env
}

fn authorize(env: &mut Env, wallet: &Keypair) {
    let ix = env.ix_authorize(&env.admin.pubkey(), &wallet.pubkey());
    env.send_as_admin(&[ix]).unwrap();
}

fn revoke(env: &mut Env, wallet: &Keypair) {
    let ix = env.ix_revoke(&env.admin.pubkey(), &wallet.pubkey());
    env.send_as_admin(&[ix]).unwrap();
}

#[test]
fn req_41_initialize_records_admin() {
    let env = setup();
    let config: Config = env.account(&env.config_pda());
    assert_eq!(config.admin, env.admin.pubkey());
}

#[test]
fn req_42_second_initialize_refused() {
    let mut env = setup();
    let ix = env.ix_initialize(&env.admin.pubkey());
    assert!(env.send_as_admin(&[ix]).is_err());
    let config: Config = env.account(&env.config_pda());
    assert_eq!(config.admin, env.admin.pubkey());
}

#[test]
fn req_01_non_admin_cannot_authorize() {
    let mut env = setup();
    let intruder = Keypair::new();
    let a = Keypair::new();
    env.fund(&intruder);
    let ix = env.ix_authorize(&intruder.pubkey(), &a.pubkey());
    expect_error(env.send(&[ix], &[&intruder]), "NotAdmin");
    assert!(env
        .svm
        .get_account(&env.attester_pda(&a.pubkey()))
        .is_none());
}

#[test]
fn req_02_admin_authorizes_attester() {
    let mut env = setup();
    let a = Keypair::new();
    authorize(&mut env, &a);
    let rec: Attester = env.account(&env.attester_pda(&a.pubkey()));
    assert!(rec.authorized);
    assert_eq!(rec.wallet, a.pubkey());
}

#[test]
fn req_43_cannot_authorize_a_revoked_wallet_again() {
    let mut env = setup();
    let a = Keypair::new();
    authorize(&mut env, &a);
    revoke(&mut env, &a);
    let ix = env.ix_authorize(&env.admin.pubkey(), &a.pubkey());
    assert!(env.send_as_admin(&[ix]).is_err());
    let rec: Attester = env.account(&env.attester_pda(&a.pubkey()));
    assert!(!rec.authorized);
}

#[test]
fn req_03_non_admin_cannot_revoke() {
    let mut env = setup();
    let intruder = Keypair::new();
    let a = Keypair::new();
    env.fund(&intruder);
    authorize(&mut env, &a);
    let ix = env.ix_revoke(&intruder.pubkey(), &a.pubkey());
    expect_error(env.send(&[ix], &[&intruder]), "NotAdmin");
    let rec: Attester = env.account(&env.attester_pda(&a.pubkey()));
    assert!(rec.authorized);
}

#[test]
fn req_04_admin_revokes_attester() {
    let mut env = setup();
    let a = Keypair::new();
    authorize(&mut env, &a);
    revoke(&mut env, &a);
    let rec: Attester = env.account(&env.attester_pda(&a.pubkey()));
    assert!(!rec.authorized);
}

#[test]
fn req_44_cannot_revoke_an_unauthorized_wallet() {
    let mut env = setup();
    let a = Keypair::new();
    authorize(&mut env, &a);
    revoke(&mut env, &a);
    let ix = env.ix_revoke(&env.admin.pubkey(), &a.pubkey());
    expect_error(env.send_as_admin(&[ix]), "AttesterNotAuthorized");
}
