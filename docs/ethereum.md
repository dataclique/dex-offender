# Ethereum track guide

Start with the [shared setup](../README.md#setup). For background, see how
[EVM contracts hold code and state](chain-models.md#evm--code-and-state-are-fused),
or compare the [Solana practice loop](solana.md#playing).

## Localnet and deployment

`devenv up` starts your practice Anvil on a fresh mainnet fork and deploys the
Ethereum levels onto it once it answers. Restarting `devenv up` gives a new
chain, so solved Ethereum levels reset; Solana and Sui keep theirs.

The fork defaults to a public endpoint; set `FORK_URL` and `FORK_BLOCK` in the
environment to use another.

To redeploy by hand against a running node:

```sh
cargo run -p ctf --bin deploy_levels -- ethereum
```

It writes `ctfs.json` and nothing else. `DEPLOY_RPC_URL` points it at another
Anvil. The Ethernaut progression test connects to `http://127.0.0.1:8545`; it
does not start Anvil or redeploy levels.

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
alloy::sol!(
    #[sol(rpc)]
    Example,
    "out/Example.sol/Example.json"
);
```

(`forge build` first — the artifact must exist when `sol!` expands.) For the
already-deployed level contracts you usually need no `sol!` at all: the ctf
level modules re-export their bindings, e.g.
`use ctf::ethereum::ethernaut::lvl11_elevator::*;` gives you `Elevator`.

If anything reports `connection refused` on port 8545, run `devenv up`. If you
redeploy by hand, the new `ctfs.json` matches the node you deployed to; a
restarted Anvil is a different chain and needs its own deployment.
