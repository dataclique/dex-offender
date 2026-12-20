# Sui track guide

Start with the [shared setup](../README.md#setup). For background, see how
[Sui gives every object its own identity](chain-models.md#sui--state-is-objects-with-intrinsic-identity),
or compare the [Solana practice loop](solana.md#playing).

## Layout

Sui wargames live under `attack/src/sui/<game>/` — lets-ctf
(`lets_ctf/hack_check_in.rs`) and mysten-ctf (`mysten_ctf/hack_lootboxes.rs`,
`hack_sabotage_arena.rs`, `hack_moving_window.rs`). Each stub header names the
goal and the pinned upstream sources; no solutions ship. The level's package and
shared object ids are documented on the target's fields.

## Localnet and deployment

The track runs on a persistent Sui localnet. `devenv up` starts it and deploys
the levels once its RPC answers; the underlying process is:

```sh
cargo run -p ctf --features sui --bin deploy_levels -- sui-genesis
sui start --network.config .sui/sui-localnet
```

The first command runs only when `.sui/sui-localnet` has no genesis yet: it
creates your offender identity at `.sui/offender.json` (created once, never
replaced) and writes a genesis that pre-funds that one address, so no faucet is
needed. State lives in the checkout's `.sui/` and survives restarts, so only one
checkout can run the chain at a time. Manual deployment is idempotent: a level
whose recorded package the chain still serves is kept, every other level is
published:

```sh
cargo run -p ctf --features sui --bin deploy_levels -- sui
```

Levels are recorded in `ctfs.json` under `"sui"`, next to the other chains. The
RPC endpoint is `http://127.0.0.1:9000`; `SUI_RPC_URL` overrides it.

## Playing

Pass `--features sui --track sui` and use the same `watch-levels sui` loop:
every save replays the current level against the persistent chain, with the same
banners and stop-at-first-unsolved gate. Progress is the chain state itself —
your solved levels stay solved across runs, and your identity persists through
`.sui/offender.json`.

```sh
cargo run -p attack --features sui -- --track sui
```
