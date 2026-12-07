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

## Build checks

```sh
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```
