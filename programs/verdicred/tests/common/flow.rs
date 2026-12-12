use anchor_lang::prelude::Pubkey;
use solana_keypair::Keypair;
use solana_signer::Signer;

use super::{Env, SendResult, BASE_TIME};

pub const DAY: i64 = 86_400;
pub const H1: [u8; 32] = [1u8; 32];
pub const H2: [u8; 32] = [2u8; 32];
pub const CID: &str = "bafybeigdyrzt5sfp7udm7hu76uh7y26nf3efuylqabf3oclgtqy55fbzdi";
pub const METHOD: u32 = 7;
pub const QTY: u64 = 500;

pub struct Fx {
    pub env: Env,
    pub owner: Keypair,
    pub a: Keypair, // the authorized, assigned Attester
    pub project: Pubkey,
    pub period: Pubkey,
}

/// A funded wallet that is registered and authorized as an Attester.
pub fn new_attester(env: &mut Env) -> Keypair {
    let w = Keypair::new();
    env.fund(&w);
    let ix = env.ix_authorize(&env.admin.pubkey(), &w.pubkey());
    env.send_as_admin(&[ix]).unwrap();
    w
}

pub fn revoke(env: &mut Env, wallet: &Pubkey) {
    let ix = env.ix_revoke(&env.admin.pubkey(), wallet);
    env.send_as_admin(&[ix]).unwrap();
}

pub fn assign(env: &mut Env, project: &Pubkey, wallet: &Pubkey) -> SendResult {
    let ix = env.ix_assign(&env.admin.pubkey(), project, wallet);
    env.send_as_admin(&[ix])
}

/// Registry ready, Attester A assigned to project 1 (methodology 7), and period 0
/// ended with evidence H1 and quantity 500 committed. Time is BASE_TIME.
pub fn setup() -> Fx {
    let mut env = Env::new();
    let ix = env.ix_initialize(&env.admin.pubkey());
    env.send_as_admin(&[ix]).unwrap();

    let owner = Keypair::new();
    env.fund(&owner);
    let a = new_attester(&mut env);

    let ix = env.ix_register_project(&owner.pubkey(), 1, METHOD);
    env.send(&[ix], &[&owner]).unwrap();
    let project = env.project_pda(&owner.pubkey(), 1);
    assign(&mut env, &project, &a.pubkey()).unwrap();

    let end = BASE_TIME - DAY;
    let ix = env.ix_register_period(&owner.pubkey(), &project, end - 90 * DAY, end);
    env.send(&[ix], &[&owner]).unwrap();
    let ix = env.ix_commit_evidence(&owner.pubkey(), &project, 0, H1, CID, QTY);
    env.send(&[ix], &[&owner]).unwrap();

    let period = env.period_pda(&project, 0);
    Fx {
        env,
        owner,
        a,
        project,
        period,
    }
}

pub fn attest(fx: &mut Fx, signer: &Keypair, hash: [u8; 32], qty: u64, method: u32) -> SendResult {
    let ix = fx
        .env
        .ix_attest(&signer.pubkey(), &fx.project, 0, hash, qty, method);
    fx.env.send(&[ix], &[signer])
}

pub fn commit(fx: &mut Fx, hash: [u8; 32], qty: u64) -> SendResult {
    let owner = fx.owner.insecure_clone();
    let ix = fx
        .env
        .ix_commit_evidence(&owner.pubkey(), &fx.project, 0, hash, CID, qty);
    fx.env.send(&[ix], &[&owner])
}

/// Registry ready, period 0 committed (H1, 500) and attested by A.
pub fn attested() -> Fx {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    fx
}

pub fn issue(fx: &mut Fx) -> SendResult {
    let owner = fx.owner.insecure_clone();
    let ix = fx.env.ix_issue_for(&owner.pubkey(), &fx.project, 0);
    fx.env.send(&[ix], &[&owner])
}
