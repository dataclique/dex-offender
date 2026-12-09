# Started by `devenv up` next to the local chains: waits for the
# persistent Surfpool RPC, then runs the idempotent Solana deployment
# (existing chain state, solved levels, and identities are preserved);
# then waits for the persistent Sui RPC and runs the idempotent Sui
# deployment the same way. The Ethereum deployment deliberately does not
# run here: it is a full redeploy that overwrites state.json, so it stays
# behind the manual deploy-levels script.
def rpc_healthy [url: string, method: string] {
    try {
        let body = ({jsonrpc: "2.0", id: 1, method: $method, params: []} | to json)
        let reply = (http post -t application/json $url $body)
        $reply.result? | is-not-empty
    } catch {
        false
    }
}

def wait_for [url: string, method: string, label: string] {
    mut ready = false
    for _ in 1..120 {
        if (rpc_healthy $url $method) {
            $ready = true
            break
        }
        sleep 500ms
    }
    if not $ready {
        print $"($label) never became healthy at ($url) within a minute; not deploying levels"
        exit 1
    }
}

wait_for http://127.0.0.1:8899 getHealth Surfpool
cargo run --locked -p ctf --bin deploy_levels -- solana
wait_for http://127.0.0.1:9000 sui_getChainIdentifier "Sui localnet"
cargo run --locked -p ctf --features sui --bin deploy_levels -- sui
