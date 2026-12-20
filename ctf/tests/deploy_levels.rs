#![cfg(unix)]
//! Exercise the deployment binary against an Anvil the test owns, never the
//! player's node.

use alloy::{
    primitives::Address,
    providers::{Provider, ProviderBuilder},
};
use std::{net::TcpListener, path::Path, process::Stdio, time::Duration};
use tokio::{process::Command, time::timeout};

/// Start an Anvil on a fresh port and wait until it answers RPC.
async fn owned_anvil() -> eyre::Result<(tokio::process::Child, String)> {
    let reservation = TcpListener::bind(("127.0.0.1", 0))?;
    let port = reservation.local_addr()?.port();
    drop(reservation);
    let child = Command::new("anvil")
        .args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let url = format!("http://127.0.0.1:{port}");
    let provider = ProviderBuilder::new().connect_http(url.parse()?);
    for _ in 0..100 {
        if provider.get_block_number().await.is_ok() {
            return Ok((child, url));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err(eyre::eyre!("owned Anvil never answered RPC on {url}"))
}

#[tokio::test]
async fn deployment_lands_on_the_node_it_is_pointed_at() -> eyre::Result<()> {
    let (anvil, url) = owned_anvil().await?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let scratch =
        root.join(".tmp/deploy-tests").join(std::process::id().to_string());
    std::fs::create_dir_all(scratch.parent().unwrap())?;
    std::fs::create_dir(&scratch)?;

    let output = timeout(
        Duration::from_secs(330),
        Command::new(env!("CARGO_BIN_EXE_deploy_levels"))
            .current_dir(&scratch)
            .arg("ethereum")
            .env("DEPLOY_RPC_URL", &url)
            .env_remove("FORK_URL")
            .env_remove("FORK_BLOCK")
            .output(),
    )
    .await??;
    let stdout = String::from_utf8_lossy(&output.stdout);
    eyre::ensure!(output.status.success(), "deployment failed: {output:?}");
    eyre::ensure!(
        stdout.contains("Deployment complete:"),
        "deployment does not announce completion: {stdout}"
    );

    // The levels must be on the test's own node, addressable through
    // ctfs.json, and nothing but ctfs.json may be written.
    let saved = std::fs::read_to_string(scratch.join("ctfs.json"))?;
    let board: serde_json::Value = serde_json::from_str(&saved)?;
    let address = board["ethereum"]["ethernaut"]["level01"]["address"]
        .as_str()
        .ok_or_else(|| eyre::eyre!("no Ethernaut level 1 address in {saved}"))?
        .parse::<Address>()?;
    let provider = ProviderBuilder::new().connect_http(url.parse()?);
    let code = provider.get_code_at(address).await?;
    eyre::ensure!(
        !code.is_empty(),
        "the deployed level has no code on the owned node"
    );
    let entries: Vec<_> = std::fs::read_dir(&scratch)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<Result<_, _>>()?;
    eyre::ensure!(
        entries == [std::ffi::OsString::from("ctfs.json")],
        "the deployment must only write ctfs.json, found {entries:?}"
    );

    drop(anvil);

    // The deployed board loads from the repository root and from the
    // crate directory, the two places the runner and the tests run from.
    let from_root = ctf::CTFs::load_from(&scratch)?;
    std::fs::create_dir(scratch.join("ctf"))?;
    let from_crate = ctf::CTFs::load_from(&scratch.join("ctf"))?;
    assert_eq!(from_root, from_crate, "both directories load one board");
    assert_eq!(from_root.ethereum.ethernaut.level01.address, address);

    std::fs::remove_dir_all(&scratch)?;
    Ok(())
}

#[tokio::test]
async fn an_empty_deployment_url_is_rejected() -> eyre::Result<()> {
    let output = timeout(
        Duration::from_secs(3),
        Command::new(env!("CARGO_BIN_EXE_deploy_levels"))
            .arg("ethereum")
            .env("DEPLOY_RPC_URL", "")
            .output(),
    )
    .await??;
    let stderr = String::from_utf8_lossy(&output.stderr);
    eyre::ensure!(!output.status.success(), "an empty URL was accepted");
    eyre::ensure!(
        stderr.contains("DEPLOY_RPC_URL"),
        "missing DEPLOY_RPC_URL diagnostic: {stderr}"
    );
    Ok(())
}
