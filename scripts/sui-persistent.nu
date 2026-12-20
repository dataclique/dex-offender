# Persistent Sui localnet for `devenv up`: create the network's genesis
# once (pre-funding the persisted offender), then run the network from it
# in the foreground so devenv owns the process. Chain state, solved
# levels and the offender identity live under .sui and survive restarts.
#
# Genesis creation needs the dev shell's cargo and sui; `devenv up` runs
# this script from that shell. Output goes to stdout because the process
# log does not carry stderr. A failed genesis ends the script with cargo's
# exit code, so the network never starts without one.

def main [] {
    ^sh -c "cargo run --locked -p ctf --features sui --bin deploy_levels -- sui-genesis 2>&1"
    ^sh -c "exec sui start --network.config .sui/sui-localnet 2>&1"
}
