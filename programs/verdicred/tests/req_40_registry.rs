mod common;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;

#[test]
fn req_40_non_authority_cannot_initialize() {
    let mut env = Env::new();
    let intruder = Keypair::new();
    env.fund(&intruder);
    let ix = env.ix_initialize(&intruder.pubkey());
    expect_error(env.send(&[ix], &[&intruder]), "NotUpgradeAuthority");
    assert!(env.svm.get_account(&env.config_pda()).is_none());
}

#[test]
fn req_40_upgrade_authority_can_initialize() {
    let mut env = Env::new();
    let ix = env.ix_initialize(&env.admin.pubkey());
    env.send_as_admin(&[ix]).unwrap();
    assert!(env.svm.get_account(&env.config_pda()).is_some());
}
