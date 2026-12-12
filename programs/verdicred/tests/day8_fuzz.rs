mod common;

use anchor_lang::prelude::Pubkey;
use common::flow::{DAY, H1, H2, METHOD};
use common::*;
use litesvm_token::CreateAssociatedTokenAccount;
use rand_chacha::{
    rand_core::{Rng, SeedableRng},
    ChaCha8Rng,
};
use solana_keypair::Keypair;
use solana_signer::Signer;
use std::collections::{HashMap, HashSet};
use verdicred::state::*;

const H3: [u8; 32] = [3u8; 32];
const HASHES: [[u8; 32]; 3] = [H1, H2, H3];

type Stats = HashMap<&'static str, (u32, u32)>; // name -> (succeeded, attempted)

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn pick(rng: &mut ChaCha8Rng, n: usize) -> usize {
    (rng.next_u64() % n as u64) as usize
}

fn chance(rng: &mut ChaCha8Rng, percent: u64) -> bool {
    rng.next_u64() % 100 < percent
}

fn bump(stats: &mut Stats, name: &'static str, ok: bool) {
    let e = stats.entry(name).or_insert((0, 0));
    e.1 += 1;
    if ok {
        e.0 += 1;
    }
}

fn tag(ok: bool) -> &'static str {
    if ok {
        "ok"
    } else {
        "refused"
    }
}

// ---------------------------------------------------------------- world and model

struct World {
    owner: Keypair,
    friend: Keypair,
    stranger: Keypair,
    attesters: Vec<Keypair>,
    project: Pubkey,
    periods: Vec<Pubkey>,
    next_start: i64,
    next_rid: u64,
    future_done: bool,
    /// Last wallet successfully assigned to the project
    assigned: Pubkey,
}

impl World {
    fn new(env: &mut Env, seed: u64) -> World {
        let owner = Keypair::new();
        let friend = Keypair::new();
        let stranger = Keypair::new();
        let attesters: Vec<Keypair> = (0..3).map(|_| Keypair::new()).collect();
        for k in [&owner, &friend, &stranger]
            .into_iter()
            .chain(attesters.iter())
        {
            env.fund(k);
        }
        let project_id = seed + 1;
        let ix = env.ix_register_project(&owner.pubkey(), project_id, METHOD);
        env.send(&[ix], &[&owner]).unwrap();
        let project = env.project_pda(&owner.pubkey(), project_id);
        // Start with a working Attester, so sequences reach issue and retire.
        // The random authorize / revoke / assign actions still change this later.
        let first = attesters[0].pubkey();
        let ix = env.ix_authorize(&env.admin.pubkey(), &first);
        env.send_as_admin(&[ix]).unwrap();
        let ix = env.ix_assign(&env.admin.pubkey(), &project, &first);
        env.send_as_admin(&[ix]).unwrap();
        World {
            owner,
            friend,
            stranger,
            attesters,
            project,
            periods: Vec::new(),
            next_start: BASE_TIME - 330 * DAY,
            next_rid: 0,
            future_done: false,
            assigned: first,
        }
    }

    /// Wallets the Admin may authorize, revoke or assign: three Attesters and the owner.
    fn pool(&self) -> Vec<Pubkey> {
        let mut v: Vec<Pubkey> = self.attesters.iter().map(|k| k.pubkey()).collect();
        v.push(self.owner.pubkey());
        v
    }
}

fn pick_attest_signer<'a>(w: &'a World, rng: &mut ChaCha8Rng) -> &'a Keypair {
    // Usually the assigned Attester; otherwise anyone, to exercise the refusals
    if chance(rng, 60) {
        if let Some(k) = w.attesters.iter().find(|k| k.pubkey() == w.assigned) {
            return k;
        }
    }
    match pick(rng, 5) {
        n @ 0..=2 => &w.attesters[n],
        3 => &w.owner,
        _ => &w.stranger,
    }
}

#[derive(PartialEq, Debug, Clone)]
struct Snap {
    hash: [u8; 32],
    cid: String,
    proposed: u64,
    approved: u64,
}

#[derive(Default)]
struct Model {
    ever_attested: HashSet<Pubkey>,
    issue_count: HashMap<Pubkey, u32>,
    issued: HashMap<Pubkey, u64>,
    retired: HashMap<Pubkey, u64>,
    snapshots: HashMap<Pubkey, Snap>,
}

// ---------------------------------------------------------------- random actions

/// Usually (75%) a period where the action can work, otherwise any period.
/// `w.periods` must not be empty.
fn pick_period(rng: &mut ChaCha8Rng, w: &World, ready: impl Fn(&Pubkey) -> bool) -> usize {
    let good: Vec<usize> = (0..w.periods.len())
        .filter(|&i| ready(&w.periods[i]))
        .collect();
    if !good.is_empty() && chance(rng, 75) {
        good[pick(rng, good.len())]
    } else {
        pick(rng, w.periods.len())
    }
}

fn has_mint(env: &Env, period: &Pubkey) -> bool {
    env.svm.get_account(&env.credit_mint_pda(period)).is_some()
}

fn act(
    env: &mut Env,
    rng: &mut ChaCha8Rng,
    w: &mut World,
    m: &mut Model,
    stats: &mut Stats,
) -> String {
    // A fresh blockhash, so a repeated action is not rejected as AlreadyProcessed
    env.svm.expire_blockhash();
    let roll = rng.next_u64() % 100;
    match roll {
        // Admin authorizes a wallet
        0..=7 => {
            let pool = w.pool();
            let t = pool[pick(rng, pool.len())];
            let ix = env.ix_authorize(&env.admin.pubkey(), &t);
            let ok = env.send_as_admin(&[ix]).is_ok();
            bump(stats, "authorize", ok);
            format!("authorize {t} -> {}", tag(ok))
        }
        // Admin revokes a wallet
        8..=13 => {
            let pool = w.pool();
            let t = pool[pick(rng, pool.len())];
            let ix = env.ix_revoke(&env.admin.pubkey(), &t);
            let ok = env.send_as_admin(&[ix]).is_ok();
            bump(stats, "revoke", ok);
            format!("revoke {t} -> {}", tag(ok))
        }
        // Admin assigns an Attester to the project
        14..=21 => {
            let pool = w.pool();
            let t = pool[pick(rng, pool.len())];
            let ix = env.ix_assign(&env.admin.pubkey(), &w.project, &t);
            let ok = env.send_as_admin(&[ix]).is_ok();
            if ok {
                w.assigned = t;
            }
            bump(stats, "assign", ok);
            format!("assign {t} -> {}", tag(ok))
        }
        // Owner registers the next period
        22..=29 => {
            if w.future_done {
                return "register_period skipped".to_string();
            }
            let len = (5 + rng.next_u64() % 25) as i64 * DAY;
            let start = w.next_start;
            let future = chance(rng, 5);
            let mut end = if future {
                BASE_TIME + 5 * DAY
            } else {
                start + len
            };
            if !future && end > BASE_TIME - DAY {
                return "register_period skipped".to_string();
            }
            if chance(rng, 5) {
                end = start; // invalid range
            }
            let ix = env.ix_register_period(&w.owner.pubkey(), &w.project, start, end);
            let ok = env.send(&[ix], &[&w.owner]).is_ok();
            if ok {
                let idx = w.periods.len() as u32;
                w.periods.push(env.period_pda(&w.project, idx));
                w.next_start = end + (rng.next_u64() % 3) as i64 * DAY;
                if future {
                    w.future_done = true;
                }
            }
            bump(stats, "register_period", ok);
            format!("register_period {start}..{end} -> {}", tag(ok))
        }
        // Owner (or a stranger) commits evidence
        30..=47 => {
            if w.periods.is_empty() {
                return "commit skipped".to_string();
            }
            let i = pick(rng, w.periods.len());
            let hash = HASHES[pick(rng, 3)];
            let qty = [500u64, 500, 100, 0][pick(rng, 4)];
            let cid = match pick(rng, 10) {
                0 => String::new(),
                1 => "x".repeat(65),
                _ => "bafy-fuzz".to_string(),
            };
            let signer = if chance(rng, 90) {
                &w.owner
            } else {
                &w.stranger
            };
            let ix =
                env.ix_commit_evidence(&signer.pubkey(), &w.project, i as u32, hash, &cid, qty);
            let ok = env.send(&[ix], &[signer]).is_ok();
            bump(stats, "commit", ok);
            format!(
                "commit p{i} hash={} qty={qty} cid_len={} -> {}",
                hash[0],
                cid.len(),
                tag(ok)
            )
        }
        // Someone attests
        48..=65 => {
            if w.periods.is_empty() {
                return "attest skipped".to_string();
            }
            let i = pick_period(rng, w, |key| {
                let p: MonitoringPeriod = env.account(key);
                p.proposed_quantity > 0
                    && p.status != PeriodStatus::Attested
                    && p.status != PeriodStatus::Issued
            });
            let p: MonitoringPeriod = env.account(&w.periods[i]);
            // Often approve exactly what is committed, so attestations succeed
            let (hash, qty) = if chance(rng, 60) {
                (p.evidence_hash, p.proposed_quantity)
            } else {
                (HASHES[pick(rng, 3)], [100u64, 500, 500][pick(rng, 3)])
            };
            let method = [7u32, 7, 7, 8][pick(rng, 4)];
            let signer = pick_attest_signer(w, rng);
            let ix = env.ix_attest(&signer.pubkey(), &w.project, i as u32, hash, qty, method);
            let ok = env.send(&[ix], &[signer]).is_ok();
            if ok {
                m.ever_attested.insert(w.periods[i]);
            }
            bump(stats, "attest", ok);
            format!(
                "attest p{i} by {} hash={} qty={qty} m={method} -> {}",
                signer.pubkey(),
                hash[0],
                tag(ok)
            )
        }
        // Owner (or a stranger) issues credits
        66..=77 => {
            if w.periods.is_empty() {
                return "issue skipped".to_string();
            }
            let i = pick_period(rng, w, |key| {
                let p: MonitoringPeriod = env.account(key);
                p.status == PeriodStatus::Attested
            });
            let signer = if chance(rng, 80) {
                &w.owner
            } else {
                &w.stranger
            };
            let ix = env.ix_issue_for(&signer.pubkey(), &w.project, i as u32);
            let ok = env.send(&[ix], &[signer]).is_ok();
            if ok {
                let mint = env.credit_mint_pda(&w.periods[i]);
                *m.issue_count.entry(w.periods[i]).or_default() += 1;
                m.issued.insert(w.periods[i], env.mint_supply(&mint));
            }
            bump(stats, "issue", ok);
            format!("issue p{i} -> {}", tag(ok))
        }
        // A holder retires credits through the program
        78..=87 => {
            if w.periods.is_empty() {
                return "retire skipped".to_string();
            }
            let i = pick_period(rng, w, |key| has_mint(env, key));
            let rid = w.next_rid;
            w.next_rid += 1;
            let holder = match pick(rng, 5) {
                0..=2 => &w.owner,
                3 => &w.friend,
                _ => &w.stranger,
            };
            // What this holder has of this period's credit (0 if no token account)
            let mint = env.credit_mint_pda(&w.periods[i]);
            let ata = env.credit_ata(&holder.pubkey(), &mint);
            let balance = if env.svm.get_account(&ata).is_some() {
                env.token_amount(&ata)
            } else {
                0
            };
            // Usually an amount the holder can afford, otherwise the edge values
            let amount = if balance > 0 && chance(rng, 70) {
                1 + rng.next_u64() % balance
            } else {
                [0u64, 1, 40, 100, 500, 501][pick(rng, 6)]
            };
            let ix = env.ix_retire(&holder.pubkey(), &w.periods[i], amount, rid);
            let ok = env.send(&[ix], &[holder]).is_ok();
            if ok {
                *m.retired.entry(w.periods[i]).or_default() += amount;
            }
            bump(stats, "retire", ok);
            format!(
                "retire p{i} by {} amount={amount} -> {}",
                holder.pubkey(),
                tag(ok)
            )
        }
        // The owner sends credits to a friend with a plain token transfer
        _ => {
            if w.periods.is_empty() {
                return "transfer skipped".to_string();
            }
            let i = pick_period(rng, w, |key| has_mint(env, key));
            let mint = env.credit_mint_pda(&w.periods[i]);
            if env.svm.get_account(&mint).is_none() {
                return "transfer skipped".to_string();
            }
            let from = env.credit_ata(&w.owner.pubkey(), &mint);
            let to = env.credit_ata(&w.friend.pubkey(), &mint);
            let balance = env.token_amount(&from);
            let amount = rng.next_u64() % (balance + 1);
            if env.svm.get_account(&to).is_none() {
                CreateAssociatedTokenAccount::new(&mut env.svm, &w.friend, &mint)
                    .owner(&w.friend.pubkey())
                    .send()
                    .unwrap();
            }
            let ix = litesvm_token::spl_token::instruction::transfer_checked(
                &anchor_spl::token_2022::ID,
                &from,
                &mint,
                &to,
                &w.owner.pubkey(),
                &[],
                amount,
                0,
            )
            .unwrap();
            let ok = env.send(&[ix], &[&w.owner]).is_ok();
            bump(stats, "transfer", ok);
            format!("transfer p{i} amount={amount} -> {}", tag(ok))
        }
    }
}

// ---------------------------------------------------------------- the rules

fn check(env: &Env, w: &World, m: &mut Model) -> Result<(), String> {
    for (i, period) in w.periods.iter().enumerate() {
        let p: MonitoringPeriod = env.account(period);
        let mint = env.credit_mint_pda(period);
        let mint_exists = env.svm.get_account(&mint).is_some();

        // REQ-34: no credits without a recorded attestation
        if mint_exists {
            if !m.ever_attested.contains(period) {
                return Err(format!(
                    "REQ-34: period {i} has credits but was never attested"
                ));
            }
            if p.status != PeriodStatus::Issued {
                return Err(format!(
                    "REQ-34: period {i} has credits but its status is {:?}",
                    p.status
                ));
            }
            if p.approved_quantity == 0 || p.attester == Pubkey::default() {
                return Err(format!(
                    "REQ-34: period {i} has credits but no approval is recorded"
                ));
            }
        }
        if p.status == PeriodStatus::Issued && !mint_exists {
            return Err(format!("period {i} is Issued but has no credit mint"));
        }

        if mint_exists {
            let issued = *m.issued.get(period).ok_or(format!(
                "period {i}: mint exists but no issuance was recorded"
            ))?;
            let count = *m.issue_count.get(period).unwrap_or(&0);

            // REQ-35: issued once, and never more than the approved quantity
            if count != 1 {
                return Err(format!("REQ-35: period {i} was issued {count} times"));
            }
            if issued > p.approved_quantity {
                return Err(format!(
                    "REQ-35: period {i} issued {issued}, approved {}",
                    p.approved_quantity
                ));
            }
            if env.mint_authority_is_set(&mint) {
                return Err(format!(
                    "REQ-35: period {i} mint authority is still set after issuance"
                ));
            }

            // REQ-37: supply equals issued minus retired through the program
            let retired = *m.retired.get(period).unwrap_or(&0);
            let supply = env.mint_supply(&mint);
            if issued != supply + retired {
                return Err(format!(
                    "REQ-37: period {i} issued {issued}, supply {supply}, retired {retired}"
                ));
            }
        }

        // REQ-36: evidence and approval never change while issued or attested by an authorized Attester
        let attester_ok = if p.status == PeriodStatus::Attested {
            let a: Attester = env.account(&env.attester_pda(&p.attester));
            a.authorized
        } else {
            false
        };
        let locked =
            p.status == PeriodStatus::Issued || (p.status == PeriodStatus::Attested && attester_ok);
        if locked {
            let now = Snap {
                hash: p.evidence_hash,
                cid: p.ipfs_cid.clone(),
                proposed: p.proposed_quantity,
                approved: p.approved_quantity,
            };
            match m.snapshots.get(period) {
                Some(before) if *before != now => {
                    return Err(format!(
                        "REQ-36: period {i} changed while locked: {before:?} -> {now:?}"
                    ));
                }
                Some(_) => {}
                None => {
                    m.snapshots.insert(*period, now);
                }
            }
        } else {
            m.snapshots.remove(period);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- runner and tests

fn base_env() -> Env {
    let mut env = Env::new();
    let ix = env.ix_initialize(&env.admin.pubkey());
    env.send_as_admin(&[ix]).unwrap();
    env
}

fn run_sequence(env: &mut Env, seed: u64, steps: usize, stats: &mut Stats) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut w = World::new(env, seed);
    let mut m = Model::default();
    let mut log: Vec<String> = Vec::new();

    for step in 0..steps {
        let what = act(env, &mut rng, &mut w, &mut m, stats);
        log.push(format!("{step:3}: {what}"));
        if let Err(msg) = check(env, &w, &mut m) {
            panic!(
                "FUZZ FAILURE seed={seed} step={step}\n{msg}\nReplay: FUZZ_SEED={seed} cargo test -p verdicred --test day8_fuzz fuzz_replay -- --nocapture\nActions:\n{}",
                log.join("\n")
            );
        }
    }
}

#[test]
fn fuzz_rules_req_34_to_37() {
    let seeds = env_u64("FUZZ_SEEDS", 25);
    let steps = env_u64("FUZZ_STEPS", 80) as usize;
    let mut env = base_env();
    let mut stats = Stats::new();
    for seed in 0..seeds {
        run_sequence(&mut env, seed, steps, &mut stats);
    }

    let mut names: Vec<_> = stats.keys().copied().collect();
    names.sort();
    for n in &names {
        let (ok, total) = stats[n];
        println!("{n:16} {ok:5} ok of {total:5}");
    }
    // The run must reach the interesting actions, or passing means nothing
    for needed in [
        "commit", "attest", "issue", "retire", "revoke", "assign", "transfer",
    ] {
        assert!(
            stats.get(needed).map_or(0, |s| s.0) > 0,
            "fuzz never succeeded at {needed}"
        );
    }
}

#[test]
fn fuzz_replay() {
    // FUZZ_SEED=123 cargo test -p verdicred --test day8_fuzz fuzz_replay -- --nocapture
    if let Some(seed) = std::env::var("FUZZ_SEED")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    {
        let mut env = base_env();
        let mut stats = Stats::new();
        run_sequence(
            &mut env,
            seed,
            env_u64("FUZZ_STEPS", 80) as usize,
            &mut stats,
        );
    }
}

/// Seeds that once failed. Add the seed here after the bug is fixed.
const REGRESSION_SEEDS: &[u64] = &[];

#[test]
fn fuzz_regression_seeds() {
    let mut env = base_env();
    let mut stats = Stats::new();
    for seed in REGRESSION_SEEDS {
        run_sequence(&mut env, *seed, 120, &mut stats);
    }
}
