# VerdiCred Devnet demo

Program: 7NyVafDX4v2jdpznKeTqZykjfoPM2C2WSY9Ha9A9wRdL
Admin: 9EZUdtnvF9oXxUBgyaXStktD8KsENkH6Q2JYp9nbU1aY
Owner: HHruJ2vQ1zzaxqJvbiCaP6wMA2K4GD5hT2rh4K6KDqbh
Attester: 9j7PE7NVvHa1o3HU8YmgdsqsGwSXj7eSNyHsoSP7DPVL

- IX-01 initialize_registry: already done on an earlier run
- IX-02 authorize_attester: already done on an earlier run
- IX-04 register_project: https://explorer.solana.com/tx/21wLFgmWiZs9STnsswJ2S1Jo6dPFQmjCzBj6NDY57Y8ntRYN6WjyKHGua9wK57iMyewxUgvbxTMsbJS8erYWvbqd?cluster=devnet
- IX-10 assign_attester (Admin): https://explorer.solana.com/tx/4fRCbqjaBsgQiS9UWUDyaEvs2SX9kntiDpnU4dKTdHi1YhCTC6Cs8jgE5w1XVWfGTkzEERsH1LJB3gdpBP8EAGDM?cluster=devnet
- IX-05 register_period (ended 5 minutes ago): https://explorer.solana.com/tx/3JQWuKwSFZgUwoSoDgYTDMkKQXUqzEJLNtWTE2LQ79hFQB6SdnEDcAfWRc2iBhThKrtUF96TqwiWj3LSgbXUpKjr?cluster=devnet
- IX-06 commit_evidence (hash + CID + quantity): https://explorer.solana.com/tx/51bDrJ15YAkBxKDeLmAjkhDdDvdUMjHQVFyRBdaURb2fgMw33fvMzGQDSu8EprvMVzMsUof22yBr3VXcqiGurCzJ?cluster=devnet
- REFUSED as expected: issue before attestation -> PeriodNotAttested
- IX-07 attest_period (signed by the assigned Attester): https://explorer.solana.com/tx/5He3XWDVXLFdnmHmv2Mhsx8Li9DgdXqzFLmvKkHpqXcNjzTyK4G2RKSEuyRGYYRJkJiomC3MaHwU5epgzGfkrkCn?cluster=devnet
- IX-08 issue_credits (mint, then mint authority removed): https://explorer.solana.com/tx/4D3jwhmbE5H1CUMznYvwg1cMi4jmbmqH7RAnbbC7tttMAZ6VyUFMxerxWs3a291rXS2cor7bgXgwNH6e3SxnEvcs?cluster=devnet
- IX-09 retire_credits (120 burned): https://explorer.solana.com/tx/3mF58QpTAAkFwjjsmwEdQCHNSexNxVaNrVbe8HeaoYqMJvxz5Unhr1gLsxZaHcPyGav7Ub5W3reuMiUn2mjRtvV3?cluster=devnet

## Final state
- Credit mint: C7Te2RHkbihwUwJFucey2V2mcTsCJNw8xmo5iPE3k5dr
- Owner balance: 380 (expected 380)
- Total supply: 380 (expected 380)
- Retirement record: holder HHruJ2vQ1zzaxqJvbiCaP6wMA2K4GD5hT2rh4K6KDqbh, amount 120
- Period status after issuance: {"issued":{}}
