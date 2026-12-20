# Started by `devenv up` once per chain (`solana` or `sui`), next to that
# chain's local node: waits for the node's RPC, then runs that chain's
# idempotent deployment (existing chain state, solved levels, and identities
# are preserved). Ethereum is deployed separately by
# deploy-ethereum-on-up.nu before the practice Anvil starts.
def rpc_healthy [url: string, method: string] {
    try {
        let body = ({jsonrpc: "2.0", id: 1, method: $method, params: []} | to json)
        let reply = (http post -t application/json $url $body)
        $reply.result? | is-not-empty
    } catch {
        false
    }
}

def wait_for [url: string, method: string, label: string, attempts: int] {
    mut ready = false
    for _ in 1..$attempts {
        if (rpc_healthy $url $method) {
            $ready = true
            break
        }
        sleep 500ms
    }
    if not $ready {
        error make {
            msg: $"($label) never became healthy at ($url) within ($attempts / 2) seconds; not deploying its levels"
        }
    }
}

# Each chain names its RPC check, how long it may take to come up, and its
# deployment command. Sui gets longer because its localnet runs a cargo
# genesis step before it serves.
let chains = {
    solana: {
        url: "http://127.0.0.1:8899"
        method: getHealth
        label: Surfpool
        attempts: 120
        command: "cargo run --locked -p ctf --bin deploy_levels -- solana"
    }
    sui: {
        url: "http://127.0.0.1:9000"
        method: sui_getChainIdentifier
        label: "Sui localnet"
        attempts: 1800
        command: "cargo run --locked -p ctf --features sui --bin deploy_levels -- sui"
    }
}

def main [chain: string = ""] {
    let selected = ($chains | get -o $chain)
    if $selected == null {
        error make {
            msg: $"unknown chain '($chain)'; expected one of: ($chains | columns | str join ', ')"
        }
    }
    wait_for $selected.url $selected.method $selected.label $selected.attempts
    # A failing deployment stops the script with cargo's exit code; its
    # error is already on stderr.
    ^sh -c $selected.command
}
