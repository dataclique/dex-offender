# DEX OFFENDER

Smart-contract CTFs with a Rust practice harness using
[Alloy](https://github.com/alloy-rs/alloy). Write attacks in the existing
`attack/` modules. Fallback is the only supplied solution.

## Setup

From the repository root:

```sh
git submodule update --init --recursive --force
git -c submodule.lib/move-over-ctf.update=checkout submodule update --init lib/move-over-ctf
direnv allow
forge build
nu scripts/build-contracts.nu
```

`devenv up` starts both practice chains: Anvil on `http://127.0.0.1:8545` from
the saved `state.json`, Surfpool on `http://127.0.0.1:8899` from the persistent
`.solana/surfpool` store, and it runs the idempotent Solana level deployment
once Surfpool is healthy. `cargo run -p ctf --bin deploy_levels` stays available
for manual deploys; `-- ethereum` or `-- solana` picks one chain.

`move-over-ctf` is initialized separately without recursion because its pinned
upstream revision contains an `openzeppelin-ui` gitlink without a URL. Its
challenge sources are preserved; the unused nested UI checkout is skipped.

Use direnv with nix-direnv. Without direnv, enter the environment manually with
`nix develop --impure`.

## Ethereum

The deployment command creates `ctfs.json` and `state.json`, then stops its
temporary Anvil. `devenv up` (or `devenv up anvil`) keeps your practice chain
running from that saved deployment; without it, start the chain yourself in a
separate terminal with `anvil --state state.json --code-size-limit 50000`.

The Ethernaut progression test connects to `http://127.0.0.1:8545`; it does not
start Anvil or redeploy levels. `--state` loads the saved deployment and writes
the updated state when Anvil exits, preserving completed levels between
sessions.

## Solana

`devenv up` (or `devenv up surfpool`) starts Surfpool on `http://127.0.0.1:8899`
from the persistent `.solana/surfpool` store in the checkout you run it from,
and deploys the Ackee levels once it is healthy. See the Solana levels section
for the underlying commands and the state/identity layout.

## Practice

Run the watcher from the repository (the track is explicit — there is no
default):

```sh
watch-levels ethereum
```

That is `cargo watch -x run` (plus the path list that makes saves in hidden Git
worktrees count). Every save reruns the level runner against your chain:

- levels you already solved print `✓ already solved` and skip their attacks;
- a level you just solved gets the full `CONGRATULATIONS` banner, in green;
- the run stops at the first unsolved or failed level and prints `Next up:`; an
  uncheckable level prints `Blocked at:` instead. Later levels are not touched.

Progression is Ethernaut 1–40, then Paradigm 2023 Hello World, then Damn
Vulnerable DeFi. The runner prints `Progress: X/N solved` when it stops at a
level, or an all-solved message after completing every level. For a single run
without watching:

```sh
cargo run -- --track ethereum
```

It connects to your practice Anvil at `http://127.0.0.1:8545`; set
`ATTACK_RPC_URL` to point it elsewhere. If it cannot reach the chain it tells
you which command to start.

`cargo test -p attack -- --nocapture` runs Ethernaut as one sequential test that
fails at the first unsolved level — a strict progress gate. CI uses the runner
instead.

Open the existing `attack/src/ethereum/ethernaut/hackNN_name.rs` for the level
you want to solve. Its header gives the goal and direct contract-source URL.
Write your solution in `Exploit::attack`; it is already wired into the runner
and the test.

`target` contains the deployed instance address and any helper addresses.
`offender` is your player account. Its provider defaults to the offender: use
`offender.provider()` for deployments and calls. Explicit `.from(...)` overrides
are supported; `roles.provider()` defaults to the deployer for setup. Do not use
real keys or funds.

Every Ethernaut level carries its upstream hint out of sight: call `hint!();`
anywhere inside your `attack()` to print it when you want it.

### Attack helper contracts

Need a Solidity contract for your attack (a fake `Building`, an exploit
contract, anything)? Write it under `attack/contracts/<game>/` and build it with
the root Foundry project:

```sh
forge build
```

The compiled artifact lands at `attack/out/<File>.sol/<Contract>.json`
(gitignored — build artifacts are never tracked in git). Import level contracts
in your Solidity via the root remappings:

```solidity
import "@ethernaut/Elevator.sol"; // lib/ethernaut/contracts/src/levels/
import "@dvd/puppet/PuppetPool.sol"; // lib/damn-vulnerable-defi/src/
```

Also available: `@paradigm-2021/`, `@paradigm-2022/`, `@paradigm-2023/`, plus
`@openzeppelin/contracts/` and the Uniswap/Safe libs from `lib/`.

In your Rust attack code, `sol!` paths are relative to the crate directory —
`attack/` — so the artifact path drops the `attack/` prefix:

```rust
use alloy::{sol, sol_types::SolContract};

sol!(
    #[sol(rpc)]
    Example,
    "out/Example.sol/Example.json"
);
```

(`forge build` first — the artifact must exist when `sol!` expands.) For the
already-deployed level contracts you usually need no `sol!` at all: the ctf
level modules re-export their bindings, e.g.
`use ctf::ethereum::ethernaut::lvl11_elevator::*;` gives you `Elevator`.

If anything reports `connection refused` on port 8545, run `devenv up` (or start
the saved-state Anvil shown above). If you deploy a new set of levels, restart
your practice chain with the matching new `state.json` so its addresses agree
with `ctfs.json`.

## Solana levels

Solana wargames live under `attack/src/solana/<game>/` — Ackee
(`ackee/hack1_ancient_vault.rs` … `hack5_guardian_escrow.rs`) and Paradigm 2022
(`paradigm2022/hack_hana.rs`). Each stub header names the goal and the pinned
upstream sources; no solutions ship. `devenv up` starts the persistent Surfpool
chain and deploys the levels; play with `watch-levels solana`.

Track guide — chain setup, identity and answer files, typed bindings, reading
and writing program state, attack programs: [`docs/solana.md`](docs/solana.md).

## Where things live

- `attack/src/ethereum/<game>/`: existing attack modules.
- `ctf/src/ethereum/<game>/`: Rust target types, Alloy bindings, setup and
  checks.
- `lib/<game>/`: pinned upstream contract sources and original challenge text.
- `lib/<game>/out/` (or the challenge's own `out/`): generated upstream Forge
  artifacts consumed directly by Alloy's `sol!` macro. These are not committed.
- `ctf/src/solana/`: persistent Surfpool targets (`ackee/`, `rpc.rs`) plus the
  LiteSVM harness still used by Paradigm 2022 hana.
- `ctf/src/sui/`: experimental Sui integration, excluded from the default build.
- `docs/`: track guides and background — [`docs/solana.md`](docs/solana.md)
  covers the Solana track end to end, and
  [`docs/chain-models.md`](docs/chain-models.md) compares the EVM, Solana, and
  Sui code/state models with a shared escrow example, per-chain vulnerability
  classes, and further reading for security learning through CTFs.

Rust compilation requires the generated artifacts. The setup commands build
attack helpers with root `forge build` and upstream contracts in place with
`nu scripts/build-contracts.nu`; no artifact-copy step is needed. Rerun them
after updating submodule pins or contract sources. The build script also
attempts the unregistered Paradigm 2023 Token Locker project; its known
stack-too-deep failure is reported as a warning, not a successful build.

## Build and formatting

```sh
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The development shell installs formatter hooks configured directly in
`flake.nix`: Nix formatting, Rust formatting, Taplo for TOML and `deno fmt` for
Markdown. Keep pinned upstream sources in `lib/` unchanged.
