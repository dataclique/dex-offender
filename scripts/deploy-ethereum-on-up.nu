# Started by `devenv up` before the practice Anvil loads its state.
# Ethereum levels are redeployed from scratch on every start: state.json is
# dropped first, so a restart resets the fork and drops solved Ethereum
# levels. A public archive endpoint is the default fork; FORK_URL and
# FORK_BLOCK override it.
if ("state.json" | path exists) {
    rm state.json
}
$env.FORK_URL = ($env.FORK_URL? | default "https://eth-mainnet.public.blastapi.io")
cargo run --locked -p ctf --bin deploy_levels -- ethereum
