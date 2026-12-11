# Requirement to test tracker

| REQ    | Day | IX    | Test function                                                                                                  | Status                                            |
| ------ | --- | ----- | -------------------------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| REQ-01 | 2   | IX-02 | req_01_non_admin_cannot_authorize                                                                              | done                                              |
| REQ-02 | 2   | IX-02 | req_02_admin_authorizes_attester                                                                               | done                                              |
| REQ-03 | 2   | IX-03 | req_03_non_admin_cannot_revoke                                                                                 | done                                              |
| REQ-04 | 2   | IX-03 | req_04_admin_revokes_attester                                                                                  | done                                              |
| REQ-05 | 3   | IX-04 | req_05_register_project_records_owner                                                                          | done                                              |
| REQ-06 | 3   | IX-04 | req_06_same_project_id_twice_refused                                                                           | done                                              |
| REQ-07 | 3   | IX-05 | req_07_non_owner_cannot_register_period                                                                        | done                                              |
| REQ-08 | 3   | IX-05 | req_08_register_period_awaiting_evidence                                                                       | done                                              |
| REQ-09 | 3   | IX-05 | req_09_end_not_after_start_refused                                                                             | done                                              |
| REQ-10 | 3   | IX-05 | req_10_period_starting_before_latest_end_refused (plus req_10_period_starting_exactly_at_previous_end_allowed) | done                                              |
| REQ-11 | 4   | IX-06 | req_11_non_owner_cannot_commit                                                                                 | done                                              |
| REQ-12 | 4   | IX-06 | req_12_commit_before_period_end_refused (plus boundary test)                                                   | done                                              |
| REQ-13 | 4   | IX-06 | req_13_zero_quantity_refused                                                                                   | done                                              |
| REQ-14 | 4   | IX-06 | req_14_commit_records_commitment                                                                               | done                                              |
| REQ-15 | 4   | IX-06 | req_15_second_commit_replaces_first                                                                            | done                                              |
| REQ-16 | 4   | IX-06 | req_16_replacement_increases_revision                                                                          | done                                              |
| REQ-17 | 5   | IX-06 | req_17_commit_after_attestation_by_authorized_attester_refused (plus omitted-record test)                      | done                                              |
| REQ-18 | 5   | IX-07 | req_18_revoked_attester_cannot_attest (plus unregistered-wallet test)                                          | done                                              |
| REQ-19 | -   | -     | retired, replaced by REQ-55                                                                                    | retired                                           |
| REQ-20 | 5   | IX-07 | req_20_period_without_evidence_refused                                                                         | done                                              |
| REQ-21 | 5   | IX-07 | req_21_wrong_evidence_hash_refused (plus r1 test)                                                              | done                                              |
| REQ-22 | 5   | IX-07 | req_22_second_attestation_by_authorized_attester_refused (plus two re-attestation tests)                       | done                                              |
| REQ-23 | 5   | IX-07 | req_23_attestation_is_recorded                                                                                 | done                                              |
| REQ-24 | 6   | IX-08 |                                                                                                                | todo                                              |
| REQ-25 | 6   | IX-08 |                                                                                                                | todo                                              |
| REQ-26 | 6   | IX-08 |                                                                                                                | todo                                              |
| REQ-27 | 6   | IX-08 |                                                                                                                | todo                                              |
| REQ-28 | 6   | IX-08 |                                                                                                                | todo                                              |
| REQ-29 | 7   | IX-09 |                                                                                                                | todo                                              |
| REQ-30 | 7   | IX-09 |                                                                                                                | todo                                              |
| REQ-31 | 7   | IX-09 |                                                                                                                | todo                                              |
| REQ-32 | 7   | IX-09 |                                                                                                                | todo                                              |
| REQ-33 | 7   | IX-09 |                                                                                                                | todo                                              |
| REQ-34 | 8   | rule  |                                                                                                                | todo                                              |
| REQ-35 | 8   | rule  |                                                                                                                | todo                                              |
| REQ-36 | 8   | rule  |                                                                                                                | todo                                              |
| REQ-37 | 8   | rule  |                                                                                                                | todo                                              |
| REQ-38 | 6   | IX-08 |                                                                                                                | todo                                              |
| REQ-39 | 6   | IX-07 |                                                                                                                | todo                                              |
| REQ-40 | 1   | IX-01 | req_40_non_authority_cannot_initialize, req_40_upgrade_authority_can_initialize                                | done                                              |
| REQ-41 | 2   | IX-01 | req_41_initialize_records_admin                                                                                | done                                              |
| REQ-42 | 2   | IX-01 | req_42_second_initialize_refused                                                                               | done                                              |
| REQ-43 | 2   | IX-02 | req_43_cannot_authorize_a_revoked_wallet_again                                                                 | done                                              |
| REQ-44 | 2   | IX-03 | req_44_cannot_revoke_an_unauthorized_wallet                                                                    | done                                              |
| REQ-45 | 7   | IX-09 |                                                                                                                | todo                                              |
| REQ-46 | 4   | IX-06 | req_46_replacement_publishes_replaced_hash                                                                     | done                                              |
| REQ-47 | 5   | IX-07 | req_47_wrong_quantity_refused                                                                                  | done                                              |
| REQ-48 | 4   | IX-06 | req_48_empty_cid_refused                                                                                       | done                                              |
| REQ-49 | 4   | IX-06 | req_49_cid_longer_than_64_refused (plus boundary test)                                                         | done                                              |
| REQ-50 | 6   | IX-06 |                                                                                                                | todo                                              |
| REQ-51 | 5   | IX-06 | req_51_commit_after_attester_revoked_resets_attestation                                                        | partial: add the issuance-refused assertion later |
| REQ-52 | 4   | IX-10 | req_52_non_admin_cannot_assign                                                                                 | done                                              |
| REQ-53 | 4   | IX-10 | req_53_admin_assigns_authorized_attester                                                                       | done                                              |
| REQ-54 | 4   | IX-10 | req_54_cannot_assign_a_revoked_attester                                                                        | done                                              |
| REQ-55 | 4   | IX-10 | req_55_cannot_assign_the_project_owner                                                                         | done                                              |
| REQ-56 | 4   | IX-10 | req_56_cannot_replace_a_still_authorized_attester (plus two extra edge tests)                                  | done                                              |
| REQ-57 | 5   | IX-07 | req_57_authorized_but_unassigned_attester_refused                                                              | done                                              |
| REQ-58 | 5   | IX-07 | req_58_project_without_assigned_attester_refused                                                               | done                                              |
| REQ-59 | 3   | IX-04 | req_59_register_project_records_methodology                                                                    | done                                              |
| REQ-60 | 5   | IX-07 | req_60_wrong_methodology_refused                                                                               | done                                              |
