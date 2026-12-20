# What is verified about each level

Start with the [shared setup](../README.md#setup). This guide records, per
level, which checks were run and which were not. None of them is a solve unless
the last column says so.

## The four checks

- **Deploy + fresh**: the level deploys on an isolated chain and its completion
  check reports unsolved on a fresh instance. Every non-fork Ethereum row below,
  Paradigm 2023 Hello World included (`hello_world_fresh`), is covered by
  `ethernaut_all_fresh` (40 tests), `ethernaut_fresh_checks` (8),
  `dvd_all_fresh` (11) and `dvd_fresh_checks` (6), all green on 2026-12-09, plus
  `paradigm_all_fresh` (32) for the levels the runner does not play. CI runs
  them on every push but has not run on this tree.
- **Check vs upstream**: the harness's completion check compared with the
  challenge's own predicate: `validateInstance` for Ethernaut, `_isSolved` for
  Damn Vulnerable DeFi, the on-chain `isSolved()` for Paradigm.
- **Initial state vs upstream**: setup compared with the upstream factory's
  `createInstance`: which contracts are deployed and with what arguments, plus
  funding amounts where both sides state them. "Deploy compared" means the
  contracts and constructor arguments match; a following clause names any
  funding that differs or was not compared. Where upstream's own setup test
  asserts only "starts unsolved", the first check already covers that.
- **Solve on record**: a solve that was actually run. The owner's solves on
  `gleb/solutions` were replayed by the runner against a scratch deployment on
  2026-12-08.

Three checks differ from upstream. Wallet Mining and King accept slightly more
than upstream does. Motorbike tests a different condition than upstream, so a
solve the harness accepts there may not satisfy upstream; the owner's code
satisfied the harness check on the replay.

Upstream's own setup-only tests were also run. Ethernaut's `testInit` passes for
the 38 levels that have a test file. Damn Vulnerable DeFi's
`test_assertInitialState` passes for the 16 suites that need no fork, one more
than the runner plays because it includes Withdrawal; the two fork-only suites,
PuppetV3 and Curvy Puppet, could not run for lack of an archive node on
2026-12-08. Curvy Puppet forks at block 20190356, deeper than any free public
endpoint served that day; on 2026-12-09 `eth-mainnet.public.blastapi.io` served
it and the harness's fork test passed, so Curvy Puppet's deployment is verified
below. On the same day upstream's `test_assertInitialState` also passed for both
fork-only suites against that endpoint, so all 16 Damn Vulnerable DeFi suites
have a recorded upstream initial-state run.

## Ethereum

| Level                                 | Deploy + fresh                                 | Check vs upstream              | Initial state vs upstream                                  | Solve on record           |
| ------------------------------------- | ---------------------------------------------- | ------------------------------ | ---------------------------------------------------------- | ------------------------- |
| Ethernaut 1 Fallback                  | yes, 2026-12-09                                | compared, matches              | deploy compared; funded 5 ether, none upstream             | owner, replayed           |
| Ethernaut 2 Fallout                   | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 3 Coin Flip                 | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 4 Telephone                 | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 5 Token                     | yes, 2026-12-09                                | compared, matches              | deploy compared; supply 21,000,000 and allotment 20 match  | owner, replayed           |
| Ethernaut 6 Delegation                | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 7 Force                     | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 8 Vault                     | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 9 King                      | yes, 2026-12-09                                | compared, more lenient         | deploy compared; instance funded 10 ether, 0.001 upstream  | owner, replayed           |
| Ethernaut 10 Re-entrancy              | yes, 2026-12-09                                | compared, matches              | deploy compared; funded 1 ether, 0.001 upstream            | owner, replayed           |
| Ethernaut 11 Elevator                 | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 12 Privacy                  | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 13 GatekeeperOne            | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 14 GatekeeperTwo            | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 15 NaughtCoin               | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 16 Preservation             | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 17 Recovery                 | yes, 2026-12-09                                | compared, matches              | deploy compared; lost address funded 0.001 ETH both        | owner, replayed           |
| Ethernaut 18 MagicNum                 | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 19 AlienCodex               | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 20 Denial                   | yes, 2026-12-09                                | compared, matches              | deploy and deposit compared, 0.001 ETH both                | owner, replayed           |
| Ethernaut 21 Shop                     | yes, 2026-12-09                                | compared, matches              | deploy compared                                            | owner, replayed           |
| Ethernaut 22 Dex                      | yes, 2026-12-09                                | compared, matches              | deploy compared; both tokens 110 supply, names match       | owner, replayed           |
| Ethernaut 23 DexTwo                   | yes, 2026-12-09                                | compared, matches              | deploy compared; both tokens 110 supply, names match       | owner, replayed           |
| Ethernaut 24 PuzzleWallet             | yes, 2026-12-09                                | compared, matches              | deploy compared; 100 ether cap and 0.001 ether entry match | owner, replayed           |
| Ethernaut 25 Motorbike                | yes, 2026-12-09                                | compared, differs              | deploy compared; engine set to 1 ether, a harness addition | owner, harness check only |
| Ethernaut 26 DoubleEntryPoint         | yes, 2026-12-09                                | compared, matches              | deploy compared; 100 ether mint matches                    | owner, replayed           |
| Ethernaut 27 GoodSamaritan            | yes, 2026-12-09                                | compared, matches              | upstream asserts unsolved only                             | none                      |
| Ethernaut 28 GatekeeperThree          | yes, 2026-12-09                                | compared, matches              | upstream asserts unsolved only                             | none                      |
| Ethernaut 29 Switch                   | yes, 2026-12-09                                | compared, matches              | upstream asserts unsolved only                             | none                      |
| Ethernaut 30 HigherOrder              | yes, 2026-12-09                                | compared, matches              | upstream asserts unsolved only                             | none                      |
| Ethernaut 31 Stake                    | yes, 2026-12-09                                | compared, matches              | upstream asserts unsolved only                             | none                      |
| Ethernaut 32 Impersonator             | yes, 2026-12-09                                | compared, matches              | compared, factory mirrored                                 | none                      |
| Ethernaut 33 Magic Animal Carousel    | yes, 2026-12-09                                | compared, matches              | upstream contract deployed unchanged                       | none                      |
| Ethernaut 34 Bet House                | yes, 2026-12-09                                | compared, matches              | upstream asserts unsolved only                             | none                      |
| Ethernaut 35 Elliptic Token           | yes, 2026-12-09                                | compared, matches              | compared, factory mirrored                                 | none                      |
| Ethernaut 36 Cashback                 | yes, 2026-12-09                                | compared, matches              | compared, factory mirrored                                 | none                      |
| Ethernaut 37 Impersonator Two         | yes, 2026-12-09                                | compared, matches              | upstream asserts unsolved only                             | none                      |
| Ethernaut 38 UniqueNFT                | yes, 2026-12-09                                | compared, matches              | no upstream test file                                      | none                      |
| Ethernaut 39 Forger                   | yes, 2026-12-09                                | compared, matches              | no upstream test file                                      | none                      |
| Ethernaut 40 NotOptimisticPortal      | yes, 2026-12-09                                | compared, matches              | no upstream test file                                      | none                      |
| Paradigm 2023 Hello World             | yes, 2026-12-09                                | by construction (`isSolved()`) | by construction, no upstream test                          | none                      |
| Damn Vulnerable DeFi 1 Unstoppable    | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 2 Naive Receiver | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 3 Truster        | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 4 Side Entrance  | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 5 The Rewarder   | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 6 Selfie         | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 7 Compromised    | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 8 Puppet         | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 9 PuppetV2       | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 10 FreeRider     | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 11 Backdoor      | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 12 Climber       | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 13 Wallet Mining | yes, 2026-12-09                                | compared, more lenient         | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 14 PuppetV3      | fork test, deployed and unsolved on 2026-12-09 | compared, matches              | fork test needs an archive node                            | none                      |
| Damn Vulnerable DeFi Curvy Puppet     | fork test, deployed and unsolved on 2026-12-09 | compared, matches              | fork test needs an archive node                            | none                      |
| Damn Vulnerable DeFi 15 ABI Smuggling | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |
| Damn Vulnerable DeFi 16 Shards        | yes, 2026-12-09                                | compared, matches              | compared, matches                                          | none                      |

## Solana

| Level                                          | Deploy + fresh                      | Check                                                                                                                    | Solve on record                                                |
| ---------------------------------------------- | ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------- |
| Ackee 1 Ancient Vault                          | yes, CI's isolated Surfpool test    | public hash commitment, found verbatim in the deployed level 2 program; the pair alone completes the level               | owner: saved submission hashes to that commitment (2026-12-09) |
| Ackee 2 Monster Battle                         | yes, CI's isolated Surfpool test    | public hash commitment, found verbatim in the deployed level 3 program, plus `reveal_secret` succeeding                  | none                                                           |
| Ackee 3 Hidden Faction                         | yes, CI's isolated Surfpool test    | the program's own `show_faction_secret` with the submitted answer                                                        | none                                                           |
| Ackee 4 Vesting                                | yes, CI's isolated Surfpool test    | the program's own `reveal_secret` with the submitted answer                                                              | none                                                           |
| Ackee 5 Guardian Escrow                        | yes, CI's isolated Surfpool test    | the program's own `obtain_secret` with the submitted answer                                                              | none                                                           |
| Paradigm 2022 hana, challenge one (test suite) | yes, `ctf/tests/hana.rs` on LiteSVM | compared with upstream `check_win`: the deposit account's token amount is zero; malformed account data reads as unsolved | none                                                           |

## Sui levels in the test suite

| Level                     | Deploy + fresh          | Check                                                                            | Solve on record |
| ------------------------- | ----------------------- | -------------------------------------------------------------------------------- | --------------- |
| lets-ctf check_in         | yes, live localnet test | the shared counter the program increments is above zero                          | none            |
| mysten-ctf lootboxes      | yes, live localnet test | the offender owns a flag of the package's type, as the upstream README describes | none            |
| mysten-ctf sabotage_arena | yes, live localnet test | fewer flags remain than at setup                                                 | none            |
| mysten-ctf moving_window  | yes, live localnet test | the offender owns a flag of the package's type, as the upstream README describes | none            |

The persistent track is covered by `sui_persistent` (2026-12-09): a genesis for
the persisted offender is created once and never rewritten, and deploying the
board twice keeps every level the chain still serves. The same flow was also run
by hand through `scripts/sui-persistent.nu` and `deploy_levels -- sui` against a
restarted network.

## Levels set up but not played by the runner

`deploy_levels` also deploys the Paradigm 2021, 2022 and 2023 suites and Damn
Vulnerable DeFi's Withdrawal. None of them had a fresh-state check before
2026-12-09, when `paradigm_all_fresh` was added; all of its 32 tests pass. Their
completion checks call each challenge's own `isSolved()`, so the predicate
comparison is by construction.

| Suite                | Levels                                                                                                                                    | Deploy + fresh                                                     |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| Paradigm 2021        | hello, babyrev, babysandbox, bank, bouncer, broker, farmer, jop, lockbox, market, rever, secure, swap, vault, yield_aggregator            | yes, all 15, 2026-12-09                                            |
| Paradigm 2021        | upgrade                                                                                                                                   | fork test, deploys and unsolved on 2026-12-09                      |
| Paradigm 2022        | fun_reversing_challenge, just_in_time, lockbox2, merkledrop, random, sourcecode, vanity                                                   | yes, all 7, 2026-12-09                                             |
| Paradigm 2022        | electric_sheep, hint_finance, rescue, stealing_sats                                                                                       | fork tests, deploy and unsolved on 2026-12-09                      |
| Paradigm 2023        | cosmic_radiation, dai_plus_plus, dragon_tyrant, dropper, enterprise_blockchain, free_real_estate, one_hundred_percent, suspicious_charity | yes, all 8, 2026-12-09                                             |
| Paradigm 2023        | black_sheep                                                                                                                               | yes: bank deployed and funded, unsolved, 2026-12-09                |
| Paradigm 2023        | grains_of_sand                                                                                                                            | fork test, deploys and unsolved on 2026-12-09                      |
| Paradigm 2023        | dodont                                                                                                                                    | fork test: real DVM holding WETH, unsolved, 2026-12-09             |
| Paradigm 2023        | skill_based_game                                                                                                                          | fork test: real blackjack contract funded, unsolved, 2026-12-09    |
| Paradigm 2023        | hopping_into_place                                                                                                                        | fork test: real bridge, player is governance, unsolved, 2026-12-09 |
| Damn Vulnerable DeFi | withdrawal                                                                                                                                | yes, 2026-12-09                                                    |

Five findings from that run:

- Dropper's check was wrong: it treated any score above zero as solved, but the
  challenge is king-of-the-hill and a fresh instance holds the maximum score.
  Fixed; the fresh test now passes.
- DoDon't's setup was incomplete: the challenge was deployed with the DVM at the
  zero address, which read as unsolved only because the zero address holds
  mainnet WETH, so the level was not solvable as set up. The harness now mirrors
  upstream's deploy script on a fork: wrap WETH, deploy the quote token, clone
  the DVM from its canonical template, initialize and fund it, buy shares, then
  deploy the challenge against it. The fork test asserts a real DVM holding WETH
  and an unsolved instance, and passes.
- Skill Based Game and Hopping Into Place had the same defect: each challenge
  was deployed against the zero address instead of the canonical mainnet
  contract it watches. Both now mirror upstream's deploy scripts on a fork, fund
  the real contract, and for Hopping Into Place hand bridge governance to the
  player as upstream does. The fork test requires the real contract, funded, and
  an unsolved instance, and passes.
- Suspicious Charity's check always returned false, so the level could never be
  completed. It now sums the player's `Donated` logs from the charity and
  requires more than 1e26, as upstream's off-chain watcher does; the summing is
  unit-tested and the fresh test passes.
- Black Sheep's setup deployed the challenge against the zero address. Upstream
  compiles its `SimpleBank` helper from Huff at deploy time through
  foundry-huff, and the flake ships no Huff compiler and nixpkgs no Huff
  package. The harness now deploys the helper's recorded initcode
  (`ctf/artifacts/paradigm_2023/simple_bank_initcode.hex`, built once with
  `huffc` and regenerated by `nu scripts/compile-simple-bank.nu`), funds it with
  10 ether and deploys the challenge against it. A unit test checks the recorded
  initcode's shape, and the fresh test requires a deployed bank holding 10 ether
  and an unsolved instance.

## What is not verified

Solve-based verification for every level whose last column reads `none`. The
reference solves that upstream ships for Ethernaut and mysten-ctf exist but were
not run from the session that recorded this guide.
