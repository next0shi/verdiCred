# VerdiCred

A Solana program that guarantees a carbon credit cannot exist without an independent attestation of its monitoring period, and that each period is issued exactly once.

VerdiCred is a ClimateTech platform that links monitoring evidence to a verifiable carbon-credit lifecycle. This repository is its on-chain core, built with Anchor 1.2.2 and Token-2022.

- Specification: `docs/VerdiCred-spec.pdf`
- Devnet program: `7NyVafDX4v2jdpznKeTqZykjfoPM2C2WSY9Ha9A9wRdL` https://explorer.solana.com/address/7NyVafDX4v2jdpznKeTqZykjfoPM2C2WSY9Ha9A9wRdL?cluster=devnet
- Demo video: <DEMO_VIDEO_URL>
- Devnet run with explorer links: `docs/devnet-demo.md`

## The guarantee

1. No credits are issued without a valid attestation by the project's assigned, authorized Attester.
2. A monitoring period is issued once. After issuance the mint has no mint authority, so nobody can mint more.
3. The approval binds the exact evidence hash, quantity and methodology the owner committed.
4. Credits can be retired by their holder. Retirement burns them and leaves a permanent record.

## How it works

1. The Registry Admin (the program's upgrade authority) initializes the registry, authorizes Attesters, and assigns one Attester to each project.
2. The project owner registers a project (with a methodology ID) and monitoring periods.
3. After a period ends, the owner commits evidence: a SHA-256 hash, an IPFS CID and a proposed quantity. The owner can replace it until it is attested, and every replacement publishes the replaced hash.
4. The assigned Attester signs an approval of that exact hash, quantity and methodology.
5. The owner claims issuance. The program creates one Token-2022 mint for that period, mints the approved quantity to the owner, and removes the mint authority.
6. A holder retires credits. The program burns them and writes a permanent retirement record.

If the Attester who approved a period is revoked, issuance is refused. The owner may recommit evidence, and the newly assigned Attester must approve it again.

## Instructions

| IX    | Instruction           | Signer                             |
| ----- | --------------------- | ---------------------------------- |
| IX-01 | `initialize_registry` | Registry Admin (upgrade authority) |
| IX-02 | `authorize_attester`  | Registry Admin                     |
| IX-03 | `revoke_attester`     | Registry Admin                     |
| IX-10 | `assign_attester`     | Registry Admin                     |
| IX-04 | `register_project`    | Project owner                      |
| IX-05 | `register_period`     | Project owner                      |
| IX-06 | `commit_evidence`     | Project owner                      |
| IX-07 | `attest_period`       | Assigned Attester                  |
| IX-08 | `issue_credits`       | Project owner                      |
| IX-09 | `retire_credits`      | Credit holder                      |

## Accounts

| Account                  | Seeds                                                |
| ------------------------ | ---------------------------------------------------- |
| Config                   | `["config"]`                                         |
| Attester                 | `["attester", wallet]`                               |
| Project                  | `["project", owner, project_id]`                     |
| MonitoringPeriod         | `["period", project, index]`                         |
| Credit mint (Token-2022) | `["credit_mint", period]`                            |
| Retirement               | `["retirement", credit_mint, holder, retirement_id]` |

## Build and test

Requirements: Rust 1.89 or newer, Solana CLI 4.1.2 and Anchor 1.2.2 (installed with AVM). Use Linux(used) or WSL2.

```bash
git clone <repo-url> && cd verdicred
anchor keys sync          # fresh clone only: creates a program keypair and updates the program ID
anchor build
cargo test -p verdicred --no-fail-fast
```

Tests run in LiteSVM and load the compiled program through the real upgradeable loader, so the upgrade-authority rule (REQ-40) is tested as written. Do not commit the generated keypair file.

Longer fuzz run of the four rules (REQ-34 to 37), with random sequences of the real instructions:

```bash
FUZZ_SEEDS=300 FUZZ_STEPS=100 cargo test -p verdicred --test day8_fuzz fuzz_rules -- --nocapture
```

A failing seed is printed and can be replayed with `FUZZ_SEED=<seed> cargo test -p verdicred --test day8_fuzz fuzz_replay -- --nocapture`.

Check that every requirement maps to an existing test:

```bash
./scripts/check_tracker.sh
```

## Devnet demo

`docs/devnet-demo.md` has the output of a full run with explorer links. To run it yourself you must deploy your own copy, because only the upgrade authority can initialize a registry:

```bash
solana program deploy target/deploy/verdicred.so --program-id target/deploy/verdicred-keypair.json
cd scripts/demo
npm install
ADMIN_KEYPAIR=<path to your deploy wallet> npm run demo
```

The script initializes the registry, authorizes an Attester, runs the whole lifecycle, shows one refusal (issuing before attestation), and prints the final balances and the retirement record.

## Limits and trust assumptions

- The program stores and compares the evidence hash and CID. It cannot tell whether the evidence is true. The guarantee is process integrity.
- One Admin wallet decides who may attest. A compromised or colluding Admin could authorize a friendly Attester. A multisig Admin is future work.
- One Attester signature is enough. There is no threshold.
- The program stops the owner's own wallet being assigned as Attester but cannot detect an Attester secretly controlled by the owner through another wallet.
- Periods are registered in time order. A skipped earlier period cannot be added later.
- Credits are plain Token-2022 tokens. Holders can transfer them directly, and a direct burn outside the program creates no retirement record.
- The same real-world site registered twice, and reused evidence hashes, are not detected on-chain.

## Roadmap

Delivery-versus-payment settlement in USDC, ownership-transfer records, off-chain signed approvals with a nonce, unassigning or replacing an Attester, methodology correction, and a multisig Admin with Attester thresholds.

## Repository layout

```
programs/verdicred/src/        program: instructions, state, errors
programs/verdicred/tests/      LiteSVM tests, shared harness in tests/common, fuzz runner
scripts/demo/                  TypeScript Devnet demo
scripts/check_tracker.sh       requirement-to-test consistency check
docs/                          tracker, audit log, change log, Devnet run, specification
```

## Requirement to test map

| REQ    | Day | IX    | Test function                                                                                                                                        | Status  |
| ------ | --- | ----- | ---------------------------------------------------------------------------------------------------------------------------------------------------- | ------- |
| REQ-01 | 2   | IX-02 | req_01_non_admin_cannot_authorize                                                                                                                    | done    |
| REQ-02 | 2   | IX-02 | req_02_admin_authorizes_attester                                                                                                                     | done    |
| REQ-03 | 2   | IX-03 | req_03_non_admin_cannot_revoke                                                                                                                       | done    |
| REQ-04 | 2   | IX-03 | req_04_admin_revokes_attester                                                                                                                        | done    |
| REQ-05 | 3   | IX-04 | req_05_register_project_records_owner                                                                                                                | done    |
| REQ-06 | 3   | IX-04 | req_06_same_project_id_twice_refused                                                                                                                 | done    |
| REQ-07 | 3   | IX-05 | req_07_non_owner_cannot_register_period                                                                                                              | done    |
| REQ-08 | 3   | IX-05 | req_08_register_period_awaiting_evidence                                                                                                             | done    |
| REQ-09 | 3   | IX-05 | req_09_end_not_after_start_refused                                                                                                                   | done    |
| REQ-10 | 3   | IX-05 | req_10_period_starting_before_latest_end_refused (plus req_10_period_starting_exactly_at_previous_end_allowed)                                       | done    |
| REQ-11 | 4   | IX-06 | req_11_non_owner_cannot_commit                                                                                                                       | done    |
| REQ-12 | 4   | IX-06 | req_12_commit_before_period_end_refused (plus boundary test)                                                                                         | done    |
| REQ-13 | 4   | IX-06 | req_13_zero_quantity_refused                                                                                                                         | done    |
| REQ-14 | 4   | IX-06 | req_14_commit_records_commitment                                                                                                                     | done    |
| REQ-15 | 4   | IX-06 | req_15_second_commit_replaces_first                                                                                                                  | done    |
| REQ-16 | 4   | IX-06 | req_16_replacement_increases_revision                                                                                                                | done    |
| REQ-17 | 5   | IX-06 | req_17_commit_after_attestation_by_authorized_attester_refused, req_17_omitting_the_attester_record_is_refused, req_17_wrong_attester_record_refused | done    |
| REQ-18 | 5   | IX-07 | req_18_revoked_attester_cannot_attest (plus unregistered-wallet test)                                                                                | done    |
| REQ-19 | -   | -     | retired, replaced by REQ-55                                                                                                                          | retired |
| REQ-20 | 5   | IX-07 | req_20_period_without_evidence_refused                                                                                                               | done    |
| REQ-21 | 5   | IX-07 | req_21_wrong_evidence_hash_refused (plus r1 test)                                                                                                    | done    |
| REQ-22 | 5   | IX-07 | req_22_second_attestation_by_authorized_attester_refused (plus two re-attestation tests)                                                             | done    |
| REQ-23 | 5   | IX-07 | req_23_attestation_is_recorded                                                                                                                       | done    |
| REQ-24 | 6   | IX-08 | req_24_non_owner_cannot_issue                                                                                                                        | done    |
| REQ-25 | 6   | IX-08 | req_25_unattested_period_cannot_issue                                                                                                                | done    |
| REQ-26 | 6   | IX-08 | req_26_second_issue_refused (plus issuance_leaves_nobody_able_to_mint_more)                                                                          | done    |
| REQ-27 | 6   | IX-08 | req_27_issue_mints_approved_quantity_to_owner                                                                                                        | done    |
| REQ-28 | 6   | IX-08 | req_28_issue_marks_period_issued                                                                                                                     | done    |
| REQ-29 | 7   | IX-09 | req_29_non_holder_cannot_retire_someone_elses_credits                                                                                                | done    |
| REQ-30 | 7   | IX-09 | req_30_retire_burns_the_amount                                                                                                                       | done    |
| REQ-31 | 7   | IX-09 | req_31_retire_creates_a_permanent_record (plus retirement_id_cannot_be_reused)                                                                       | done    |
| REQ-32 | 7   | IX-09 | req_32_retire_more_than_balance_refused                                                                                                              | done    |
| REQ-33 | 7   | IX-09 | req_33_retire_zero_refused                                                                                                                           | done    |
| REQ-34 | 8   | rule  | fuzz_rules_req_34_to_37                                                                                                                              | done    |
| REQ-35 | 8   | rule  | fuzz_rules_req_34_to_37                                                                                                                              | done    |
| REQ-36 | 8   | rule  | fuzz_rules_req_34_to_37                                                                                                                              | done    |
| REQ-37 | 8   | rule  | fuzz_rules_req_34_to_37                                                                                                                              | done    |
| REQ-38 | 6   | IX-08 | req_38_revoked_attester_cannot_issue (plus omitted-record test)                                                                                      | done    |
| REQ-39 | 6   | IX-07 | req_39_attestation_after_issuance_refused                                                                                                            | done    |
| REQ-40 | 1   | IX-01 | req_40_non_authority_cannot_initialize, req_40_upgrade_authority_can_initialize                                                                      | done    |
| REQ-41 | 2   | IX-01 | req_41_initialize_records_admin                                                                                                                      | done    |
| REQ-42 | 2   | IX-01 | req_42_second_initialize_refused                                                                                                                     | done    |
| REQ-43 | 2   | IX-02 | req_43_cannot_authorize_a_revoked_wallet_again                                                                                                       | done    |
| REQ-44 | 2   | IX-03 | req_44_cannot_revoke_an_unauthorized_wallet                                                                                                          | done    |
| REQ-45 | 7   | IX-09 | req_45_unrelated_mint_cannot_be_retired                                                                                                              | done    |
| REQ-46 | 4   | IX-06 | req_46_replacement_publishes_replaced_hash                                                                                                           | done    |
| REQ-47 | 5   | IX-07 | req_47_wrong_quantity_refused                                                                                                                        | done    |
| REQ-48 | 4   | IX-06 | req_48_empty_cid_refused                                                                                                                             | done    |
| REQ-49 | 4   | IX-06 | req_49_cid_longer_than_64_refused (plus boundary test)                                                                                               | done    |
| REQ-50 | 6   | IX-06 | req_50_commit_after_issuance_refused                                                                                                                 | done    |
| REQ-51 | 5   | IX-06 | req_51_commit_after_attester_revoked_resets_attestation, req_51_issuance_refused_until_the_new_attester_attests                                      | done    |
| REQ-52 | 4   | IX-10 | req_52_non_admin_cannot_assign                                                                                                                       | done    |
| REQ-53 | 4   | IX-10 | req_53_admin_assigns_authorized_attester                                                                                                             | done    |
| REQ-54 | 4   | IX-10 | req_54_cannot_assign_a_revoked_attester                                                                                                              | done    |
| REQ-55 | 4   | IX-10 | req_55_cannot_assign_the_project_owner                                                                                                               | done    |
| REQ-56 | 4   | IX-10 | req_56_cannot_replace_a_still_authorized_attester (plus two extra edge tests)                                                                        | done    |
| REQ-57 | 5   | IX-07 | req_57_authorized_but_unassigned_attester_refused                                                                                                    | done    |
| REQ-58 | 5   | IX-07 | req_58_project_without_assigned_attester_refused                                                                                                     | done    |
| REQ-59 | 3   | IX-04 | req_59_register_project_records_methodology                                                                                                          | done    |
| REQ-60 | 5   | IX-07 | req_60_wrong_methodology_refused                                                                                                                     | done    |


[Link to all tests passed.webm](https://github.com/user-attachments/assets/d62a09cf-d54f-4307-8d48-ca97791aa976)

<img width="1366" height="768" alt="deployed-devnet" src="https://github.com/user-attachments/assets/57114335-e379-4e61-bdd6-e971822c0d02" />

## Team 19 Capstone Assignment.

Khalid, Tejas and Wayan.

https://github.com/wayphantomme
https://github.com/TejasAror
https://github.com/next0shi
