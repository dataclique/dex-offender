use ctf::Roles;
use eyre::{WrapErr, eyre};
use std::{
    ffi::OsStr,
    net::{SocketAddr, TcpListener},
    process::{ExitStatus, Stdio},
    time::Duration,
};
use tokio::{
    io::{AsyncBufRead, AsyncBufReadExt, BufReader, Lines},
    process::{Child, Command},
    time::timeout,
};

#[tokio::main]
async fn main() -> eyre::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let chain =
        parse_chain(&args.iter().map(String::as_str).collect::<Vec<_>>())?;
    if matches!(chain, Chain::SolanaReset) {
        return reset_level_one().await;
    }
    if matches!(chain, Chain::Ethereum | Chain::All) {
        deploy_ethereum().await?;
    }
    if matches!(chain, Chain::Solana | Chain::All) {
        deploy_solana().await?;
    }
    #[cfg(feature = "sui")]
    if matches!(chain, Chain::SuiGenesis) {
        return sui_genesis();
    }
    #[cfg(feature = "sui")]
    if matches!(chain, Chain::Sui) {
        deploy_sui().await?;
    }
    Ok(())
}

/// Create the persistent Sui network's genesis unless it already has one.
#[cfg(feature = "sui")]
fn sui_genesis() -> eyre::Result<()> {
    let created = ctf::sui::deploy::ensure_genesis()?;
    let dir = ctf::sui::deploy::state_dir().display().to_string();
    if created {
        println!(
            "Sui network genesis created in {dir}; it pre-funds the persisted offender"
        );
    } else {
        println!(
            "Sui network genesis already present in {dir}; left untouched"
        );
    }
    Ok(())
}

/// Deploy the Sui levels onto the running persistent localnet, keeping
/// every level the chain still serves.
#[cfg(feature = "sui")]
async fn deploy_sui() -> eyre::Result<()> {
    println!("Setting up Sui CTFs...");
    let url = ctf::sui::deploy::rpc_url()?;
    let report = ctf::sui::deploy::deploy_persistent(
        std::path::Path::new("ctfs.json"),
        &url,
    )
    .await?;
    for name in &report.deployed {
        println!("deployed {name}");
    }
    for name in &report.kept {
        println!("kept {name} (already served by {url})");
    }
    println!("Sui levels ready on {url}; saved to ctfs.json under \"sui\"");
    Ok(())
}

/// Deploy the Ackee Bootcamp levels onto the persistent Solana localnet.
async fn deploy_solana() -> eyre::Result<()> {
    println!("Setting up Solana CTFs...");
    let url = ctf::solana::rpc::rpc_url()?;
    let keypair_path = ctf::solana::rpc::keypair_path();
    let offender =
        ctf::solana::rpc::deploy_level_one(&url, &keypair_path).await?;
    println!(
        "Ancient Vault ready at {}",
        ctf::solana::ackee::level_1::PROGRAM_ID
    );
    println!("RPC: {url}");
    println!("Offender: {}", offender.pubkey());
    println!("Offender keypair: {}", keypair_path.display());
    let actors = ctf::solana::ackee::AckeeActors::load_or_create(
        &ctf::solana::rpc::ackee_actors_path(),
    )?;
    ctf::solana::ackee::deploy_levels_two_to_five(
        offender.rpc_client(),
        offender.keypair.as_ref(),
        &actors,
    )
    .await?;
    println!("Ackee levels 1-5 ready. Play with: cargo run");
    Ok(())
}

/// Clear Ancient Vault's on-chain state. A wrong `access_vault` attempt
/// creates the vault account and every later attempt fails, so the level
/// needs a reset on the persistent chain.
async fn reset_level_one() -> eyre::Result<()> {
    let url = ctf::solana::rpc::rpc_url()?;
    let offender = ctf::solana::SolActor::from_file(
        &url,
        ctf::solana::rpc::keypair_path(),
    )?;
    let rpc = offender.rpc_client();
    let target = ctf::solana::ackee::level_1::Target::from_rpc(rpc).await?;
    ctf::solana::rpc::reset_account(rpc, &target.vault_pda()).await?;
    println!(
        "Ancient Vault state cleared at {}; the level can be attempted again.",
        target.vault_pda()
    );
    Ok(())
}

async fn deploy_ethereum() -> eyre::Result<()> {
    // Non-secret override for isolated deployment runs; practice uses 8545.
    let port = match std::env::var("DEPLOY_PORT") {
        Ok(value) => value
            .parse::<u16>()
            .wrap_err("DEPLOY_PORT must be a port number")?,
        Err(std::env::VarError::NotPresent) => 8901,
        Err(error) => return Err(error.into()),
    };
    eyre::ensure!(port != 0, "DEPLOY_PORT must be between 1 and 65535");
    let endpoint = SocketAddr::from(([127, 0, 0, 1], port));
    let reservation = TcpListener::bind(endpoint).wrap_err_with(|| {
        format!(
            "deployment port {port} is already in use; not touching that node"
        )
    })?;

    println!("Spawning owned Anvil on port {port}...");
    let mut command = Command::new("anvil");
    command
        .kill_on_drop(true)
        .env("NO_COLOR", "1")
        .stdout(Stdio::piped())
        .arg("--host")
        .arg("127.0.0.1")
        .arg("--port")
        .arg(port.to_string())
        .arg("--code-size-limit")
        .arg("50000")
        .arg("--dump-state")
        .arg("state.json")
        .arg("--state-interval")
        .arg("1");
    match (std::env::var("FORK_URL"), std::env::var("FORK_BLOCK")) {
        (Ok(url), _) if !url.is_empty() => {
            println!("Forking mainnet (FORK_URL set)");
            command.arg("--fork-url").arg(url).arg("--hardfork").arg("cancun");
            if let Ok(block) = std::env::var("FORK_BLOCK")
                && !block.is_empty()
            {
                command.arg("--fork-block-number").arg(block);
            }
        }
        _ => println!("No FORK_URL set; fork-gated levels stay undeployed"),
    }
    drop(reservation);
    let mut anvil = command.spawn()?;
    let mut output_task = None;

    let result: eyre::Result<()> = async {
        let stdout = anvil
            .stdout
            .take()
            .ok_or_else(|| eyre!("owned Anvil stdout is missing"))?;
        let mut lines = BufReader::new(stdout).lines();
        println!(
            "Waiting for the owned Anvil to report its listening endpoint..."
        );
        timeout(
            Duration::from_secs(10),
            confirm_owned_listener(&mut lines, endpoint),
        )
        .await
        .wrap_err("owned Anvil startup timed out")??;
        // Drain private startup/account data and RPC chatter without displaying it.
        output_task = Some(tokio::spawn(async move {
            while lines.next_line().await?.is_some() {}
            Ok::<_, std::io::Error>(())
        }));
        eyre::ensure!(
            anvil.try_wait()?.is_none(),
            "owned Anvil exited after readiness"
        );
        let roles = Roles::new(&format!("http://{endpoint}"))?;

        println!("Setting up Ethereum CTFs...");
        let ethereum = timeout(
            Duration::from_secs(300),
            ctf::ethereum::set_up_ethereum(&roles),
        )
        .await
        .wrap_err("deployment did not finish within 300 seconds")??;
        println!("Saving levels to ctfs.json...");
        ctf::CTFs::save_ethereum(std::path::Path::new("ctfs.json"), &ethereum)?;
        tokio::time::sleep(Duration::from_secs(2)).await;
        Ok(())
    }
    .await;

    let shutdown = stop_owned_anvil(&mut anvil, OsStr::new("kill")).await;
    let drained: eyre::Result<()> = if let Some(mut task) = output_task {
        match timeout(Duration::from_secs(1), &mut task).await {
            Ok(Ok(read)) => read.map_err(Into::into),
            Ok(Err(error)) => Err(error.into()),
            Err(error) => {
                task.abort();
                Err(error.into())
            }
        }
    } else {
        Ok(())
    };
    deployment_outcome(result, shutdown, drained)?;
    println!(
        "Deployment complete: ctfs.json and state.json saved; owned Anvil stopped."
    );
    Ok(())
}

/// What a deployment run covers; the default is every chain.
enum Chain {
    All,
    Ethereum,
    Solana,
    /// Deploy the Sui levels onto the running persistent localnet.
    #[cfg(feature = "sui")]
    Sui,
    /// Create the persistent Sui network's genesis once.
    #[cfg(feature = "sui")]
    SuiGenesis,
    /// Clear Ancient Vault's state so level 1 can be attempted again.
    SolanaReset,
}

fn parse_chain(args: &[&str]) -> eyre::Result<Chain> {
    eyre::ensure!(
        args.len() <= 2,
        "pass at most one chain: ethereum, solana, sui, or none for both"
    );
    let chain = match args {
        [] => return Ok(Chain::All),
        [single] => *single,
        [flag, value] => {
            eyre::ensure!(
                *flag == "--chain",
                "pass at most one chain: ethereum, solana, sui, or none for both"
            );
            *value
        }
        _ => unreachable!("bounded above"),
    };
    match chain {
        "ethereum" => Ok(Chain::Ethereum),
        "solana" => Ok(Chain::Solana),
        "solana-reset" => Ok(Chain::SolanaReset),
        #[cfg(feature = "sui")]
        "sui" => Ok(Chain::Sui),
        #[cfg(feature = "sui")]
        "sui-genesis" => Ok(Chain::SuiGenesis),
        #[cfg(feature = "sui")]
        other => Err(eyre!(
            "unknown target {other:?}; use ethereum, solana, solana-reset, sui, sui-genesis, or no flag for all chains"
        )),
        #[cfg(not(feature = "sui"))]
        other => Err(eyre!(
            "unknown target {other:?}; use ethereum, solana, solana-reset, or no flag for both chains"
        )),
    }
}

async fn confirm_owned_listener<R: AsyncBufRead + Unpin>(
    lines: &mut Lines<R>,
    expected: SocketAddr,
) -> eyre::Result<()> {
    while let Some(line) = lines.next_line().await? {
        if let Some(address) = line.strip_prefix("Listening on ") {
            let address: SocketAddr = address.trim().parse().wrap_err(
                "owned Anvil reported a malformed listening endpoint",
            )?;
            eyre::ensure!(
                address == expected,
                "owned Anvil reported another endpoint; refusing RPC"
            );
            return Ok(());
        }
    }
    Err(eyre!("owned Anvil exited without confirming its listening endpoint"))
}

async fn force_stop(child: &mut Child) -> eyre::Result<()> {
    timeout(Duration::from_secs(3), child.kill()).await.wrap_err(
        "owned Anvil could not be reaped after forced termination",
    )??;
    Ok(())
}

async fn stop_owned_anvil(
    child: &mut Child,
    signal_program: &OsStr,
) -> eyre::Result<()> {
    if let Some(status) = child.try_wait()? {
        return Err(eyre!("owned Anvil exited unexpectedly: {status}"));
    }
    let pid = child
        .id()
        .ok_or_else(|| eyre!("owned Anvil has no running process"))?;
    let signal = timeout(
        Duration::from_secs(2),
        Command::new(signal_program)
            .kill_on_drop(true)
            .arg("-TERM")
            .arg(pid.to_string())
            .status(),
    )
    .await;
    if !matches!(signal, Ok(Ok(status)) if status.success()) {
        force_stop(child).await?;
        return Err(eyre!(
            "graceful Anvil shutdown failed; owned process force-stopped"
        ));
    }
    let status = match timeout(Duration::from_secs(5), child.wait()).await {
        Ok(Ok(status)) => status,
        _ => {
            force_stop(child).await?;
            return Err(eyre!(
                "owned Anvil did not stop gracefully; force-stopped"
            ));
        }
    };
    eyre::ensure!(
        expected_shutdown(status),
        "owned Anvil shutdown failed: {status}"
    );
    Ok(())
}

fn deployment_outcome(
    result: eyre::Result<()>,
    shutdown: eyre::Result<()>,
    drained: eyre::Result<()>,
) -> eyre::Result<()> {
    let mut outcome = result;
    for (label, next) in
        [("Anvil shutdown", shutdown), ("Anvil output drain", drained)]
    {
        if let Err(additional) = next {
            outcome = match outcome {
                Ok(()) => Err(additional.wrap_err(label)),
                Err(primary) => Err(primary
                    .wrap_err(format!("{label} also failed: {additional:#}"))),
            };
        }
    }
    outcome
}

fn expected_shutdown(status: ExitStatus) -> bool {
    status.success() || {
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            status.signal() == Some(15)
        }
        #[cfg(not(unix))]
        {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_failures_keep_all_diagnostics() -> eyre::Result<()> {
        let result = deployment_outcome(
            Err(eyre!("deployment failure")),
            Err(eyre!("shutdown failure")),
            Err(eyre!("drain failure")),
        );
        let error = result.expect_err("failure must not become success");
        let message = format!("{error:#}");
        for expected in
            ["deployment failure", "shutdown failure", "drain failure"]
        {
            eyre::ensure!(
                message.contains(expected),
                "lost a concurrent failure: {expected}"
            );
        }
        Ok(())
    }

    #[test]
    fn subprocess_fixture() {
        match std::env::var("DEX_DEPLOY_TEST_CHILD").as_deref() {
            Ok("exit") => std::process::exit(7),
            Ok("sleep") => std::thread::sleep(Duration::from_secs(60)),
            _ => {}
        }
    }

    fn fixture(mode: &str) -> std::io::Result<Child> {
        Command::new(std::env::current_exe()?)
            .args(["--exact", "tests::subprocess_fixture"])
            .env("DEX_DEPLOY_TEST_CHILD", mode)
            .kill_on_drop(true)
            .spawn()
    }

    #[tokio::test]
    async fn shutdown_failure_still_kills_and_reaps_the_child()
    -> eyre::Result<()> {
        let mut child = fixture("sleep")?;
        let missing = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("nonexistent-deploy-signal-program");
        eyre::ensure!(
            !missing.exists(),
            "test signal path unexpectedly exists"
        );
        let outcome = stop_owned_anvil(&mut child, missing.as_os_str()).await;
        let reaped = child.id().is_none();
        if !reaped {
            child.kill().await?;
        }
        eyre::ensure!(
            outcome.is_err(),
            "a failed graceful shutdown must be reported"
        );
        eyre::ensure!(reaped, "shutdown failure leaked its owned child");
        Ok(())
    }

    #[tokio::test]
    async fn shutdown_forces_and_reaps_an_unresponsive_child()
    -> eyre::Result<()> {
        let mut child = fixture("sleep")?;
        let outcome = stop_owned_anvil(&mut child, OsStr::new("true")).await;
        let reaped = child.id().is_none();
        if !reaped {
            child.kill().await?;
        }
        eyre::ensure!(
            outcome.is_err(),
            "forced termination must not announce success"
        );
        eyre::ensure!(reaped, "shutdown timeout leaked its owned child");
        Ok(())
    }

    #[tokio::test]
    async fn shutdown_sends_term_and_reaps_its_child() -> eyre::Result<()> {
        let mut child = fixture("sleep")?;
        stop_owned_anvil(&mut child, OsStr::new("kill")).await?;
        eyre::ensure!(
            child.id().is_none(),
            "graceful shutdown did not reap its child"
        );
        Ok(())
    }

    #[tokio::test]
    async fn shutdown_rejects_an_unexpected_child_exit() -> eyre::Result<()> {
        let mut child = fixture("exit")?;
        let status = child.wait().await?;
        eyre::ensure!(
            status.code() == Some(7),
            "fixture did not exit as expected"
        );
        let outcome = stop_owned_anvil(&mut child, OsStr::new("kill")).await;
        eyre::ensure!(
            outcome.is_err(),
            "unexpected Anvil failure must not announce success"
        );
        Ok(())
    }

    #[tokio::test]
    async fn readiness_rejects_a_different_endpoint() -> eyre::Result<()> {
        let mut lines =
            BufReader::new(&b"Listening on 127.0.0.1:18892\n"[..]).lines();
        let result =
            confirm_owned_listener(&mut lines, "127.0.0.1:18891".parse()?)
                .await;
        eyre::ensure!(
            result.is_err(),
            "another endpoint is not ownership proof"
        );
        Ok(())
    }

    #[tokio::test]
    async fn readiness_rejects_exit_without_listening() -> eyre::Result<()> {
        let mut lines =
            BufReader::new(&b"Error: address already in use\n"[..]).lines();
        let result =
            confirm_owned_listener(&mut lines, "127.0.0.1:18891".parse()?)
                .await;
        eyre::ensure!(
            result.is_err(),
            "an unrelated TCP listener must not count as readiness"
        );
        Ok(())
    }

    #[tokio::test]
    async fn readiness_accepts_the_owned_childs_endpoint() -> eyre::Result<()> {
        let mut lines =
            BufReader::new(&b"Listening on 127.0.0.1:18891\n"[..]).lines();
        confirm_owned_listener(&mut lines, "127.0.0.1:18891".parse()?).await
    }

    #[test]
    fn no_arguments_deploy_every_chain() -> eyre::Result<()> {
        assert!(matches!(parse_chain(&[])?, Chain::All));
        Ok(())
    }

    #[test]
    fn chain_arguments_select_one_chain() -> eyre::Result<()> {
        assert!(matches!(parse_chain(&["ethereum"])?, Chain::Ethereum));
        assert!(matches!(parse_chain(&["solana"])?, Chain::Solana));
        assert!(matches!(parse_chain(&["solana-reset"])?, Chain::SolanaReset));
        #[cfg(feature = "sui")]
        assert!(matches!(parse_chain(&["sui"])?, Chain::Sui));
        #[cfg(feature = "sui")]
        assert!(matches!(parse_chain(&["sui-genesis"])?, Chain::SuiGenesis));
        #[cfg(feature = "sui")]
        assert!(matches!(parse_chain(&["--chain", "sui"])?, Chain::Sui));
        assert!(matches!(
            parse_chain(&["--chain", "ethereum"])?,
            Chain::Ethereum
        ));
        assert!(matches!(parse_chain(&["--chain", "solana"])?, Chain::Solana));
        Ok(())
    }

    #[test]
    fn unknown_or_extra_arguments_are_rejected() {
        assert!(parse_chain(&["cardano"]).is_err());
        assert!(parse_chain(&["ethereum", "solana"]).is_err());
        assert!(parse_chain(&["--chain"]).is_err());
    }
}
