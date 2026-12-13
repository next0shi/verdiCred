# Change log

## v1 build

- Day 1: harness, REQ-40 spike (real upgrade authority via litesvm-loader), Token-2022 smoke test
- Day 2: IX-01 to IX-03, REQ-01 to 04, 40 to 44
- Day 3: IX-04, IX-05, REQ-05 to 10, 59
- Day 4: IX-10, IX-06 first half, REQ-11 to 16, 46, 48, 49, 52 to 56
- Day 5: IX-07, REQ-17, 51, R1 test
- Day 6: IX-08, REQ-24 to 28, 38, 39, 50
- Day 7: IX-09 (Tejas's, with a mut fix), REQ-29 to 33, 45
- Day 8: fuzz runner, REQ-34 to 37
- Day 9: audit, attack tests, tracker script
- Day 10: Devnet deployment, TypeScript demo script, `docs/devnet-demo.md` with explorer links
- Day 11: README, specification export, as-built notes, repository cleanup
- Day 12: clean-clone check, deployed binary verified against main, final Devnet run, v1.0.0 tag

## Differences from the spec

- REQ-26, 06, 42, 43: refusal comes from account creation failing, not a custom error.
- REQ-45: refusal comes from the PDA seeds check.
