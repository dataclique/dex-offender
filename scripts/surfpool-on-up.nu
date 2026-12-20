# The practice Surfpool, started by `devenv up` on a database under
# .solana so solved levels and identities survive restarts. The state
# directory is created first: a fresh checkout has none, and Surfpool
# cannot open its database under a missing directory. Output is merged
# into stdout because the devenv process log reports stdout.
if not (".solana" | path exists) {
    mkdir .solana
}
^sh -c "surfpool start --offline --no-deploy --no-tui --no-studio --host 127.0.0.1 --port 8899 --ws-port 8900 --db .solana/surfpool --surfnet-id dex-offender 2>&1"
