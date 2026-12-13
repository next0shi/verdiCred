# VerdiCred Devnet demo

Program: 7NyVafDX4v2jdpznKeTqZykjfoPM2C2WSY9Ha9A9wRdL
Admin: 9EZUdtnvF9oXxUBgyaXStktD8KsENkH6Q2JYp9nbU1aY
Owner: HHruJ2vQ1zzaxqJvbiCaP6wMA2K4GD5hT2rh4K6KDqbh
Attester: 9j7PE7NVvHa1o3HU8YmgdsqsGwSXj7eSNyHsoSP7DPVL

- IX-01 initialize_registry: already done on an earlier run
- IX-02 authorize_attester: already done on an earlier run
- IX-04 register_project: https://explorer.solana.com/tx/4gJNLkJrrfXqgfKf3w6CgNvTXY8hDVgGmXwnDnrE2mf6Rvd4saA863pQ78XFnt9R3VLVzhRETQCz7J9V2o9UhuDL?cluster=devnet
- IX-10 assign_attester (Admin): https://explorer.solana.com/tx/c88mdeCbpusrrgjo9HNRLqGAamLPp6Ar7qBSGry8zyPwmmMvr8GnLykDgfpcif3wj1aBA3ak9qPBnEjKkiKAsTy?cluster=devnet
- IX-05 register_period (ended 5 minutes ago): https://explorer.solana.com/tx/YEU7ubWnrobHZz9pVScAyVh8Rhyb8DVyHWGKNJLcaj1gudkZUcZqVB6G8uua5tYSpWP3xxQ1gurF4ykZ2MFDCNu?cluster=devnet
- IX-06 commit_evidence (hash + CID + quantity): https://explorer.solana.com/tx/5mhZDePyREc82bGRoQpW7RRY9JkBHo8ewLYRUk6vC9nLF2SDmvjBrNk9P28Th2RA2QzETDhqpJbKub4hmEbQUiY?cluster=devnet
- REFUSED as expected: issue before attestation -> PeriodNotAttested
- IX-07 attest_period (signed by the assigned Attester): https://explorer.solana.com/tx/oEe36ksmJS25xuj9j1TVT37jxscjmSwPq4ckdzEyquY4qZNW1jBpn42RqjoRQk9JumQK7fgTdAkcE1F2nk2fFGE?cluster=devnet
- IX-08 issue_credits (mint, then mint authority removed): https://explorer.solana.com/tx/9zSauYFp1uu1gjYEaYR6JhzWwiM5uAVokV77ubNvk913fBx7MPk5QMEGejYdiABMLaDnssr1N1KLwuZrXsNwWTK?cluster=devnet
- IX-09 retire_credits (120 burned): https://explorer.solana.com/tx/38DxbLC3gn5GQqcu3T8725F7dQe5rsWFdSVXFT2NfxwU8sKFWdJCh26xRS7QoLkbevuvaN8AVTmQDFYhWDzC6Kt?cluster=devnet

## Final state
- Credit mint: H8HgkSXnMsJWoHxC3UKkmN6xgRPF4JG3AUg7WrHh8QgQ
- Owner balance: 380 (expected 380)
- Total supply: 380 (expected 380)
- Retirement record: holder HHruJ2vQ1zzaxqJvbiCaP6wMA2K4GD5hT2rh4K6KDqbh, amount 120
- Period status after issuance: {"issued":{}}
