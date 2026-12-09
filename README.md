# DEX OFFENDER

Smart-contract CTFs with a Rust practice harness. Write solutions in the
existing level scaffolds under `attack/src/`.

## Setup

From the repository root:

```sh
git submodule update --init --recursive --force
git -c submodule.lib/move-over-ctf.update=checkout submodule update --init lib/move-over-ctf
direnv allow
forge build
nu scripts/build-contracts.nu
```

Without direnv, enter the locked shell with `nix develop --impure`. The separate
`move-over-ctf` command skips a nested UI gitlink with no upstream URL.

Start the practice services with `devenv up`. Follow the guide for your track
for deployment and play:

- [Ethereum](docs/ethereum.md)
- [Solana](docs/solana.md)
- [How the chain models compare](docs/chain-models.md)

## Level status

`owner commit` means a commit titled `solve ...` on `gleb/solutions` claims a
solve. `repo` means a solution ships in the repository. Both are claims about
the setup as it was at that commit. Rows marked `replayed and solved` were run
by the runner against a scratch deployment on that date. Every other row has no
recorded solve on the current setup, there is no automated solve check, and any
such row can hide a broken setup. Update the row in the commit that records a
solve.

A setup check means the level deployed on an isolated chain and its completion
check reported unsolved on a fresh instance. It is not a solve. The Ethereum
rows that need no fork passed that on 2026-12-08 through `ethernaut_all_fresh`,
`ethernaut_fresh_checks`, `dvd_all_fresh` and `dvd_fresh_checks`, which CI runs
on every push. The fork-only rows, PuppetV3 and Curvy Puppet, have fork tests
that need an archive node; Curvy Puppet has no row here. The Ackee rows are
covered by CI's isolated Surfpool test, last seen green on master at 2aa367a.
The Ackee 1 and 2 answer checks compare against public hash commitments; on
2026-12-08 each was found verbatim in the deployed program that applies it, so
the harness judges those answers by the same commitment the chain does.

A predicate comparison is not a solve. On 2026-12-08 the completion checks of
all 40 Ethernaut levels were compared with each upstream factory's
`validateInstance` and those of all 16 Damn Vulnerable DeFi levels with each
test's `_isSolved`. Three differ from upstream: Wallet Mining and King accept a
little more than upstream does, and Motorbike tests a different condition, so a
solve the harness accepts there may not satisfy upstream. The Paradigm levels
need no comparison: their checks call each challenge's own on-chain
`isSolved()`.

The initial state of the 15 Damn Vulnerable DeFi levels other than Curvy Puppet
was compared with each upstream test's setup constants on 2026-12-08: token
supplies, pool and vault balances, reserves, prices and distribution amounts
match. For Ethernaut 27-37 the upstream initial-state tests assert only that the
instance starts unsolved, which the fresh checks cover, except for Impersonator,
Elliptic Token and Cashback, whose factory setups the harness mirrors with the
same constants, and Magic Animal Carousel, which deploys upstream's own contract
unchanged. UniqueNFT, Forger and NotOptimisticPortal have no upstream test file
in the pinned checkout. Upstream's own setup-only test, `testInit`, passes for
all 38 levels that have one (2026-12-08). Damn Vulnerable DeFi's
`test_assertInitialState` passes for the 16 levels that need no fork
(2026-12-09); the two fork-only ones need an archive node. Paradigm 2023 Hello
World ships no test; the harness deploys it exactly as upstream does, with no
constructor arguments, and its check is the challenge's own `isSolved()`. The
four Sui levels in the test suite check on-chain state: owning a flag of the
package's type for lootboxes and moving_window, which is what their upstream
READMEs describe; fewer flags remaining than at setup for sabotage_arena; and
the shared counter above zero for check_in.

### Ethereum

| Level                                 | Solve claim  | Source                                                                                             |
| ------------------------------------- | ------------ | -------------------------------------------------------------------------------------------------- |
| Ethernaut 1 Fallback                  | repo         | hack01_fallback.rs; replayed and solved on a scratch chain, 2026-12-08                             |
| Ethernaut 2 Fallout                   | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 3 Coin Flip                 | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 4 Telephone                 | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 5 Token                     | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 6 Delegation                | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 7 Force                     | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 8 Vault                     | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 9 King                      | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 10 Re-entrancy              | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 11 Elevator                 | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 12 Privacy                  | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 13 GatekeeperOne            | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 14 GatekeeperTwo            | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 15 NaughtCoin               | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 16 Preservation             | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 17 Recovery                 | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 18 MagicNum                 | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 19 AlienCodex               | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 20 Denial                   | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 21 Shop                     | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 22 Dex                      | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 23 DexTwo                   | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 24 PuzzleWallet             | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 25 Motorbike                | owner commit | gleb/solutions; satisfied the harness check on the 2026-12-08 replay, see the Motorbike note above |
| Ethernaut 26 DoubleEntryPoint         | owner commit | gleb/solutions; replayed and solved on a scratch chain, 2026-12-08                                 |
| Ethernaut 27 GoodSamaritan            | none         |                                                                                                    |
| Ethernaut 28 GatekeeperThree          | none         |                                                                                                    |
| Ethernaut 29 Switch                   | none         |                                                                                                    |
| Ethernaut 30 HigherOrder              | none         |                                                                                                    |
| Ethernaut 31 Stake                    | none         |                                                                                                    |
| Ethernaut 32 Impersonator             | none         |                                                                                                    |
| Ethernaut 33 Magic Animal Carousel    | none         |                                                                                                    |
| Ethernaut 34 Bet House                | none         |                                                                                                    |
| Ethernaut 35 Elliptic Token           | none         |                                                                                                    |
| Ethernaut 36 Cashback                 | none         |                                                                                                    |
| Ethernaut 37 Impersonator Two         | none         |                                                                                                    |
| Ethernaut 38 UniqueNFT                | none         |                                                                                                    |
| Ethernaut 39 Forger                   | none         |                                                                                                    |
| Ethernaut 40 NotOptimisticPortal      | none         |                                                                                                    |
| Paradigm 2023 Hello World             | none         |                                                                                                    |
| Damn Vulnerable DeFi 1 Unstoppable    | none         |                                                                                                    |
| Damn Vulnerable DeFi 2 Naive Receiver | none         |                                                                                                    |
| Damn Vulnerable DeFi 3 Truster        | none         |                                                                                                    |
| Damn Vulnerable DeFi 4 Side Entrance  | none         |                                                                                                    |
| Damn Vulnerable DeFi 5 The Rewarder   | none         |                                                                                                    |
| Damn Vulnerable DeFi 6 Selfie         | none         |                                                                                                    |
| Damn Vulnerable DeFi 7 Compromised    | none         |                                                                                                    |
| Damn Vulnerable DeFi 8 Puppet         | none         |                                                                                                    |
| Damn Vulnerable DeFi 9 PuppetV2       | none         |                                                                                                    |
| Damn Vulnerable DeFi 10 FreeRider     | none         |                                                                                                    |
| Damn Vulnerable DeFi 11 Backdoor      | none         |                                                                                                    |
| Damn Vulnerable DeFi 12 Climber       | none         |                                                                                                    |
| Damn Vulnerable DeFi 13 Wallet Mining | none         |                                                                                                    |
| Damn Vulnerable DeFi 14 PuppetV3      | none         |                                                                                                    |
| Damn Vulnerable DeFi 15 ABI Smuggling | none         |                                                                                                    |
| Damn Vulnerable DeFi 16 Shards        | none         |                                                                                                    |

### Solana

| Level                   | Solve claim  | Source                                              |
| ----------------------- | ------------ | --------------------------------------------------- |
| Ackee 1 Ancient Vault   | owner commit | gleb/solutions; predates the answer gate in a912851 |
| Ackee 2 Monster Battle  | none         |                                                     |
| Ackee 3 Hidden Faction  | none         |                                                     |
| Ackee 4 Vesting         | none         |                                                     |
| Ackee 5 Guardian Escrow | none         |                                                     |

Ackee 1 now also needs a verified `submit_answer!`; see
[the Solana guide](docs/solana.md#playing).

## Build checks

```sh
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```
