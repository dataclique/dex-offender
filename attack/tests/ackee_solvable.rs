//! Clanker verification of the Ackee levels on a Surfpool of this test's
//! own. Identities live under this checkout's `.solana`, never the
//! practice checkout's.

use ctf::solana::{ackee, rpc};
use solana_rpc_client::nonblocking::rpc_client::RpcClient;
use std::{
    net::TcpListener,
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};

struct Localnet {
    child: Option<Child>,
    directory: PathBuf,
    port: u16,
    ws_port: u16,
}

impl Localnet {
    fn new() -> eyre::Result<Self> {
        let rpc = TcpListener::bind("127.0.0.1:0")?;
        let ws = TcpListener::bind("127.0.0.1:0")?;
        let directory = std::env::temp_dir().join(format!(
            "dex-offender-clanker-surfpool-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|since| since.as_nanos())
                .unwrap_or_default(),
        ));
        std::fs::create_dir_all(directory.join("keys"))?;
        Ok(Self {
            child: None,
            directory,
            port: rpc.local_addr()?.port(),
            ws_port: ws.local_addr()?.port(),
        })
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    async fn start(&mut self) -> eyre::Result<()> {
        self.child = Some(
            Command::new("surfpool")
                .current_dir(&self.directory)
                .args([
                    "start",
                    "--offline",
                    "--no-deploy",
                    "--no-tui",
                    "--no-studio",
                    "--host",
                    "127.0.0.1",
                    "--port",
                    &self.port.to_string(),
                    "--ws-port",
                    &self.ws_port.to_string(),
                    "--db",
                    "state.sqlite",
                    "--surfnet-id",
                    "clanker-ackee",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?,
        );
        let client =
            RpcClient::new_with_timeout(self.url(), Duration::from_secs(1));
        tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                eyre::ensure!(
                    self.child.as_mut().expect("spawned").try_wait()?.is_none(),
                    "owned Surfpool exited before readiness"
                );
                if client.get_health().await.is_ok() {
                    return Ok::<(), eyre::Report>(());
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await??;
        Ok(())
    }
}

impl Drop for Localnet {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            if child.try_wait().is_ok_and(|status| status.is_none()) {
                let _ = child.kill();
            }
            let _ = child.wait();
        }
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[tokio::test]
async fn ackee_levels_are_solvable() -> eyre::Result<()> {
    let mut localnet = Localnet::new()?;
    localnet.start().await?;
    let url = localnet.url();
    let keypair = localnet.directory.join("keys").join("offender.json");
    unsafe {
        std::env::set_var("SOLANA_RPC_URL", &url);
        std::env::set_var("SOLANA_KEYPAIR", &keypair);
    }

    let offender = rpc::deploy_level_one(&url, &keypair).await?;
    let actors = ackee::AckeeActors::load_or_create(&rpc::ackee_actors_path())?;
    let client = offender.rpc_client();
    ackee::deploy_levels_two_to_five(
        client,
        offender.keypair.as_ref(),
        &actors,
    )
    .await?;

    let results =
        attack::solana::ackee::clanker::clanker_run(&offender, &actors).await;
    drop(localnet);
    results
}
