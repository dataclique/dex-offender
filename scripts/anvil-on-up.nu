# The practice Anvil, started by `devenv up`. Every start is a fresh chain
# forked from mainnet through a public archive endpoint, so solved Ethereum
# levels reset on restart; FORK_URL and FORK_BLOCK override the fork. The
# node's output is merged into stdout so the process log keeps it.
let args = [
    "anvil"
    "--host"
    "127.0.0.1"
    "--code-size-limit"
    "50000"
    "--fork-url"
    ($env.FORK_URL? | default "https://eth-mainnet.public.blastapi.io")
    "--hardfork"
    "cancun"
]
let args = if ($env.FORK_BLOCK? | is-not-empty) {
    $args | append ["--fork-block-number" $env.FORK_BLOCK]
} else {
    $args
}
let command = ($args | each {|arg| $"'($arg)'" } | str join " ")
^sh -c $"($command) 2>&1"
