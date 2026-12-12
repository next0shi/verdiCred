mod common;
use anchor_lang::prelude::Pubkey;
use common::flow::*;
use common::*;
use solana_instruction::Instruction;
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::*;

/// Replaces one account in an instruction with another, as an attacker would.
fn swap_account(ix: &mut Instruction, from: &Pubkey, to: &Pubkey) {
    let mut found = false;
    for m in ix.accounts.iter_mut() {
        if m.pubkey == *from {
            m.pubkey = *to;
            found = true;
        }
    }
    assert!(found, "account to swap was not in the instruction");
}

#[test]
fn audit_attest_rejects_a_period_from_another_project() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    let owner2 = Keypair::new();
    let project2 = fx.env.seed_project(&owner2.pubkey(), 2, METHOD, a.pubkey());
    let period2 = fx.env.seed_period(
        &project2,
        0,
        BASE_TIME - 100 * DAY,
        BASE_TIME - DAY,
        PeriodStatus::AwaitingAttestation,
    );
    let mut ix = fx
        .env
        .ix_attest(&a.pubkey(), &fx.project, 0, H1, QTY, METHOD);
    swap_account(&mut ix, &fx.period, &period2);
    assert!(fx.env.send(&[ix], &[&a]).is_err());
    let p: MonitoringPeriod = fx.env.account(&period2);
    assert_eq!(p.status, PeriodStatus::AwaitingAttestation);
}

#[test]
fn audit_commit_cannot_unlock_with_another_revoked_attesters_record() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    attest(&mut fx, &a, H1, QTY, METHOD).unwrap(); // A attested and is still authorized
    let c = new_attester(&mut fx.env);
    revoke(&mut fx.env, &c.pubkey()); // C is revoked, but did not attest
    let owner = fx.owner.insecure_clone();
    let a_rec = fx.env.attester_pda(&a.pubkey());
    let c_rec = fx.env.attester_pda(&c.pubkey());
    let mut ix = fx
        .env
        .ix_commit_evidence(&owner.pubkey(), &fx.project, 0, H2, CID, QTY);
    swap_account(&mut ix, &a_rec, &c_rec);
    assert!(fx.env.send(&[ix], &[&owner]).is_err());
    let p: MonitoringPeriod = fx.env.account(&fx.period);
    assert_eq!(p.status, PeriodStatus::Attested);
    assert_eq!(p.evidence_hash, H1);
}

#[test]
fn audit_issue_cannot_use_a_different_attesters_record() {
    let mut fx = attested();
    let a = fx.a.insecure_clone();
    let b = new_attester(&mut fx.env); // authorized, but did not attest
    revoke(&mut fx.env, &a.pubkey()); // the Attester of record is revoked
    let owner = fx.owner.insecure_clone();
    let a_rec = fx.env.attester_pda(&a.pubkey());
    let b_rec = fx.env.attester_pda(&b.pubkey());
    let mut ix = fx.env.ix_issue_for(&owner.pubkey(), &fx.project, 0);
    swap_account(&mut ix, &a_rec, &b_rec);
    assert!(fx.env.send(&[ix], &[&owner]).is_err());
    assert!(fx
        .env
        .svm
        .get_account(&fx.env.credit_mint_pda(&fx.period))
        .is_none());
}

#[test]
fn audit_assign_cannot_use_a_different_revoked_record() {
    let mut fx = setup(); // A is assigned and still authorized
    let a = fx.a.insecure_clone();
    let d = new_attester(&mut fx.env);
    revoke(&mut fx.env, &d.pubkey()); // D is revoked but not assigned
    let e = new_attester(&mut fx.env); // the wallet the Admin wants to assign
    let a_rec = fx.env.attester_pda(&a.pubkey());
    let d_rec = fx.env.attester_pda(&d.pubkey());
    let mut ix = fx
        .env
        .ix_assign(&fx.env.admin.pubkey(), &fx.project, &e.pubkey());
    swap_account(&mut ix, &a_rec, &d_rec);
    assert!(fx.env.send_as_admin(&[ix]).is_err());
    let p: Project = fx.env.account(&fx.project);
    assert_eq!(p.assigned_attester, a.pubkey());
}

#[test]
fn audit_issue_rejects_the_legacy_token_program() {
    let mut fx = attested();
    let owner = fx.owner.insecure_clone();
    let mut ix = fx.env.ix_issue_for(&owner.pubkey(), &fx.project, 0);
    let legacy: Pubkey = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        .parse()
        .unwrap();
    swap_account(&mut ix, &anchor_spl::token_2022::ID, &legacy);
    assert!(fx.env.send(&[ix], &[&owner]).is_err());
    assert!(fx
        .env
        .svm
        .get_account(&fx.env.credit_mint_pda(&fx.period))
        .is_none());
}

#[test]
fn audit_instructions_fit_the_default_compute_budget() {
    let mut fx = setup();
    let a = fx.a.insecure_clone();
    let attest_meta = attest(&mut fx, &a, H1, QTY, METHOD).unwrap();
    let issue_meta = issue(&mut fx).unwrap();
    let owner = fx.owner.insecure_clone();
    let ix = fx.env.ix_retire(&owner.pubkey(), &fx.period, 10, 0);
    let retire_meta = fx.env.send(&[ix], &[&owner]).unwrap();
    for (name, meta) in [
        ("attest", attest_meta),
        ("issue", issue_meta),
        ("retire", retire_meta),
    ] {
        println!("{name}: {} compute units", meta.compute_units_consumed);
        assert!(
            meta.compute_units_consumed < 200_000,
            "{name} is too expensive"
        );
    }
}
