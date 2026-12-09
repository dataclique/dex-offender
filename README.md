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
- [Sui](docs/sui.md)
- [How the chain models compare](docs/chain-models.md)
- [What is verified about each level](docs/verification.md)

## Level status

`owner commit` means a commit titled `solve ...` on `gleb/solutions` claims a
solve. `repo` means a solution ships in the repository. Both are claims about
the setup as it was at that commit. Rows marked `replayed and solved` were run
by the runner against a scratch deployment on that date. Every other row has no
recorded solve on the current setup, there is no automated solve check, and any
such row can hide a broken setup. Update the row in the commit that records a
solve.

What is verified about each level, per level, is recorded in
[the verification guide](docs/verification.md): deployment and
unsolved-on-fresh, the completion check against upstream, the initial state
against upstream, and whether a solve was ever run. The guide also lists what is
not verified.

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

| Level                   | Solve claim  | Source                                                              |
| ----------------------- | ------------ | ------------------------------------------------------------------- |
| Ackee 1 Ancient Vault   | owner commit | saved submission hashes to level 2's public commitment (2026-12-09) |
| Ackee 2 Monster Battle  | none         |                                                                     |
| Ackee 3 Hidden Faction  | none         |                                                                     |
| Ackee 4 Vesting         | none         |                                                                     |
| Ackee 5 Guardian Escrow | none         |                                                                     |

Ackee 1 completes on a verified `submit_answer!` alone; see
[the Solana guide](docs/solana.md#playing).

### Sui

| Level                     | Solve claim | Source |
| ------------------------- | ----------- | ------ |
| lets-ctf check_in         | none        |        |
| mysten-ctf lootboxes      | none        |        |
| mysten-ctf sabotage_arena | none        |        |
| mysten-ctf moving_window  | none        |        |

See [the Sui guide](docs/sui.md#playing).

## Build checks

```sh
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```
