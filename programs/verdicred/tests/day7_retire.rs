#![allow(clippy::result_large_err)]

mod common;
use anchor_lang::prelude::Pubkey;
use common::flow::*;
use common::*;
use litesvm_token::{CreateAssociatedTokenAccount, CreateMint, MintTo};
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::Retirement;

/// Issued period 0: the owner holds 500 credits.
fn issued() -> (Fx, Keypair, Pubkey, Pubkey) {
    let mut fx = attested();
    issue(&mut fx).unwrap();
    let owner = fx.owner.insecure_clone();
    let mint = fx.env.credit_mint_pda(&fx.period);
    let ata = fx.env.credit_ata(&owner.pubkey(), &mint);
    (fx, owner, mint, ata)
}

fn retire(fx: &mut Fx, holder: &Keypair, amount: u64, id: u64) -> SendResult {
    let ix = fx.env.ix_retire(&holder.pubkey(), &fx.period, amount, id);
    fx.env.send(&[ix], &[holder])
}

#[test]
fn req_30_retire_burns_the_amount() {
    let (mut fx, owner, mint, ata) = issued();
    retire(&mut fx, &owner, 40, 0).unwrap();
    assert_eq!(fx.env.token_amount(&ata), QTY - 40);
    assert_eq!(fx.env.mint_supply(&mint), QTY - 40);
}

#[test]
fn req_31_retire_creates_a_permanent_record() {
    let (mut fx, owner, mint, _ata) = issued();
    retire(&mut fx, &owner, 40, 7).unwrap();
    let key = fx.env.retirement_pda(&mint, &owner.pubkey(), 7);
    let r: Retirement = fx.env.account(&key);
    assert_eq!(r.holder, owner.pubkey());
    assert_eq!(r.credit_mint, mint);
    assert_eq!(r.amount, 40);
    assert_eq!(r.retired_at, BASE_TIME);
    // A second retirement leaves the first record untouched
    retire(&mut fx, &owner, 10, 8).unwrap();
    let r: Retirement = fx.env.account(&key);
    assert_eq!(r.amount, 40);
}

#[test]
fn retirement_id_cannot_be_reused() {
    let (mut fx, owner, _mint, ata) = issued();
    retire(&mut fx, &owner, 40, 1).unwrap();
    assert!(retire(&mut fx, &owner, 10, 1).is_err());
    assert_eq!(fx.env.token_amount(&ata), QTY - 40);
}

#[test]
fn req_29_non_holder_cannot_retire_someone_elses_credits() {
    let (mut fx, _owner, mint, ata) = issued();
    let attacker = Keypair::new();
    fx.env.fund(&attacker);
    let ix = fx
        .env
        .ix_retire_with_mint(&attacker.pubkey(), &fx.period, &mint, &ata, 10, 0);
    expect_error(fx.env.send(&[ix], &[&attacker]), "NotTokenOwner");
    assert_eq!(fx.env.token_amount(&ata), QTY);
}

#[test]
fn req_32_retire_more_than_balance_refused() {
    let (mut fx, owner, _mint, ata) = issued();
    expect_error(retire(&mut fx, &owner, QTY + 1, 0), "InsufficientBalance");
    assert_eq!(fx.env.token_amount(&ata), QTY);
}

#[test]
fn req_33_retire_zero_refused() {
    let (mut fx, owner, _mint, ata) = issued();
    expect_error(retire(&mut fx, &owner, 0, 0), "ZeroAmount");
    assert_eq!(fx.env.token_amount(&ata), QTY);
}

#[test]
fn req_45_unrelated_mint_cannot_be_retired() {
    let (mut fx, owner, _mint, _ata) = issued();
    let fake_mint = CreateMint::new(&mut fx.env.svm, &owner)
        .authority(&owner.pubkey())
        .decimals(0)
        .send()
        .unwrap();
    let fake_ata = CreateAssociatedTokenAccount::new(&mut fx.env.svm, &owner, &fake_mint)
        .owner(&owner.pubkey())
        .send()
        .unwrap();
    MintTo::new(&mut fx.env.svm, &owner, &fake_mint, &fake_ata, 100)
        .owner(&owner)
        .send()
        .unwrap();

    let ix = fx
        .env
        .ix_retire_with_mint(&owner.pubkey(), &fx.period, &fake_mint, &fake_ata, 10, 0);
    // Refused because the mint is not this period's credit mint (a PDA seeds mismatch)
    assert!(fx.env.send(&[ix], &[&owner]).is_err());
    assert_eq!(fx.env.token_amount(&fake_ata), 100);
    let record = fx.env.retirement_pda(&fake_mint, &owner.pubkey(), 0);
    assert!(fx.env.svm.get_account(&record).is_none());
}
