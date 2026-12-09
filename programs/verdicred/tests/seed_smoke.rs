mod common;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use verdicred::state::*;

#[test]
fn seeded_state_round_trips() {
    let mut env = Env::new();
    let owner = Keypair::new();
    let attester = Keypair::new();
    env.seed_config();
    let att = env.seed_attester(&attester.pubkey(), true);
    let project = env.seed_project(&owner.pubkey(), 1, 7, attester.pubkey());
    let period = env.seed_attested_period(&project, 0, &attester.pubkey(), 500);

    let a: Attester = env.account(&att);
    assert!(a.authorized);
    let p: MonitoringPeriod = env.account(&period);
    assert_eq!(p.status, PeriodStatus::Attested);
    assert_eq!(p.approved_quantity, 500);
    let pr: Project = env.account(&project);
    assert_eq!(pr.period_count, 1);
    assert_eq!(pr.methodology_id, 7);
}
