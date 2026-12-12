# Audit log

| ID  | Area          | Finding                                                                      | Severity | Action                                      | Status   |
| --- | ------------- | ---------------------------------------------------------------------------- | -------- | ------------------------------------------- | -------- |
| A1  | IX-08 / IX-09 | Second issuance is refused by "mint already in use", not PeriodAlreadyIssued | Low      | Documented in IX-08 card, test accepts both | done     |
| A2  | IX-09         | Unissued period error is named PeriodNotAttested                             | Low      | Rename to NotVerdiCredMint                  | done     |
| A3  | IX-09         | credit_mint was missing mut, so burns failed                                 | High     | Fixed before merge                          | done     |
| A4  | Error enum    | NotImplemented variant left over from stubs                                  | Low      | Remove                                      | done     |
| A5  | REQ-45        | Unrelated mint is refused by a seeds mismatch, not NotVerdiCredMint          | Low      | Documented                                  | done     |
| A6  | Fuzz          | Few issuances in short runs                                                  | Info     | Run 300 seeds before release                | done     |
| A7  | Trust         | Single Admin wallet and single Attester signature                            | Info     | Declared assumptions 2, 3                   | accepted |
| A8  | Lint          | clippy: unnecessary map_or in IX-08, bool assert in ix_09 test               | Low      | Fixed                                       | done     |
