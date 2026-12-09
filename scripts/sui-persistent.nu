# Persistent Sui localnet for `devenv up`: create the network's genesis
# once (pre-funding the persisted offender), then run the network from it
# in the foreground so devenv owns the process. Chain state, solved
# levels and the offender identity live under .sui and survive restarts.
#
# Genesis creation needs the dev shell's cargo and sui; `devenv up` runs
# this script from that shell.

def main [] {
  let genesis = (cargo run --locked -p ctf --features sui --bin deploy_levels -- sui-genesis | complete)
  if $genesis.exit_code != 0 {
    error make { msg: $"sui genesis failed: ($genesis.stderr)" }
  }
  print ($genesis.stdout | str trim)
  exec sui start --network.config .sui/sui-localnet
}
