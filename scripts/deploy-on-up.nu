# Started by `devenv up` once per chain (`ethereum`, `solana` or `sui`),
# next to that chain's local node: waits for the node's RPC, then runs that
# chain's level deployment onto it. Solana and Sui deployments are
# idempotent (existing chain state, solved levels, and identities are
# preserved). Ethereum deploys onto the fresh Anvil that `devenv up` just
# started. Each deployment's output is merged into stdout so the process
# log keeps any error it prints.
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
        # On stdout: the process log does not carry stderr.
        print $"($label) never became healthy at ($url) within ($attempts / 2) seconds; not deploying its levels"
        exit 1
    }
}

# Each chain names its RPC check, how long it may take to come up, and its
# deployment command. Sui gets longest because its localnet runs a cargo
# genesis step before it serves.
let chains = {
    ethereum: {
        url: "http://127.0.0.1:8545"
        method: eth_blockNumber
        label: Anvil
        attempts: 240
        command: "cargo run --locked -p ctf --bin deploy_levels -- ethereum"
    }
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
        print $"unknown chain '($chain)'; expected one of: ($chains | columns | str join ', ')"
        exit 1
    }
    wait_for $selected.url $selected.method $selected.label $selected.attempts
    # A failing deployment ends the script with cargo's exit code.
    ^sh -c $"($selected.command) 2>&1"
}
