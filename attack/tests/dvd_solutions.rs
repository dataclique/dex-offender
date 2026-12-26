//! Clanker verification: which Damn Vulnerable DeFi levels are solvable,
//! on a chain this test deploys itself. Reports every level.

use alloy::providers::Provider as _;
use ctf::{Exploit as _, Level as _};
use std::{
    future::Future,
    path::PathBuf,
    pin::Pin,
    process::Stdio,
    time::{Duration, Instant},
};
use tokio::process::{Child, Command};

use attack::ethereum::damn_vulnerable_defi::{
    hack01_unstoppable, hack02_naive_receiver, hack03_truster,
    hack04_side_entrance, hack05_the_rewarder, hack06_selfie,
    hack07_compromised, hack08_puppet, hack09_puppet_v2, hack10_free_rider,
    hack11_backdoor, hack12_climber, hack15_abi_smuggling, hack16_shards,
    hack17_withdrawal,
};

struct Chain {
    _anvil: Child,
    _scratch: tempfile::TempDir,
    url: String,
    previous_cwd: PathBuf,
}

impl Drop for Chain {
    fn drop(&mut self) {
        let _ = std::env::set_current_dir(&self.previous_cwd);
    }
}

async fn chain() -> eyre::Result<Chain> {
    let reservation = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    let port = reservation.local_addr()?.port();
    drop(reservation);
    let anvil = Command::new("anvil")
        .args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let url = format!("http://127.0.0.1:{port}");
    let roles = ctf::Roles::new(&url)?;
    let deadline = Instant::now() + Duration::from_secs(30);
    while roles.provider().get_block_number().await.is_err() {
        eyre::ensure!(
            Instant::now() < deadline,
            "the owned Anvil never answered RPC on {url}"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let ethereum = ctf::ethereum::set_up_ethereum(&roles).await?;
    let scratch = tempfile::tempdir()?;
    ctf::CTFs::save_ethereum(&scratch.path().join("ctfs.json"), &ethereum)?;
    let board_dir = scratch.path().to_path_buf();
    let chain = Chain {
        _anvil: anvil,
        _scratch: scratch,
        url,
        previous_cwd: std::env::current_dir()?,
    };
    std::env::set_current_dir(board_dir)?;
    Ok(chain)
}

/// Run one attack and the level's check the way the runner does. Upstream
/// counts the player's transactions from a fresh account, so the nonce is
/// reset before the attack and set to what an attack costs in a single
/// transaction before the check.
async fn solved<E: ctf::Exploit>(url: &str, exploit: E) -> eyre::Result<()>
where
    E::Target: ctf::Level,
{
    let roles = ctf::Roles::new(url)?;
    let _ = roles
        .provider()
        .raw_request::<_, ()>(
            "anvil_setNonce".into(),
            (roles.offender.address(), 0u64),
        )
        .await;
    let target = E::Target::from_file()?;
    let before = target.check(&roles).await?;
    if before {
        return Ok(());
    }
    exploit.attack(&target, &roles.offender).await?;
    let _ = roles
        .provider()
        .raw_request::<_, ()>(
            "anvil_setNonce".into(),
            (roles.offender.address(), 1u64),
        )
        .await;
    eyre::ensure!(
        target.check(&roles).await?,
        "exploit for {} ran without error but the level check still fails",
        target.name()
    );
    Ok(())
}

#[tokio::test]
async fn which_dvd_levels_are_solvable() -> eyre::Result<()> {
    let chain = chain().await?;
    let url = chain.url.as_str();
    // Attacks build their own roles through the runner's override.
    unsafe { std::env::set_var("ATTACK_RPC_URL", url) };
    let cases: Vec<(
        &str,
        Pin<Box<dyn Future<Output = eyre::Result<()>> + Send>>,
    )> = vec![
        // First: its check wants an exact balance at the shared recovery
        // account, which earlier levels change.
        ("07 Compromised", Box::pin(solved(url, hack07_compromised::Exploit))),
        ("01 Unstoppable", Box::pin(solved(url, hack01_unstoppable::Exploit))),
        (
            "02 NaiveReceiver",
            Box::pin(solved(url, hack02_naive_receiver::Exploit)),
        ),
        ("03 Truster", Box::pin(solved(url, hack03_truster::Exploit))),
        (
            "04 SideEntrance",
            Box::pin(solved(url, hack04_side_entrance::Exploit)),
        ),
        ("05 TheRewarder", Box::pin(solved(url, hack05_the_rewarder::Exploit))),
        ("06 Selfie", Box::pin(solved(url, hack06_selfie::Exploit))),
        ("08 Puppet", Box::pin(solved(url, hack08_puppet::Exploit))),
        ("09 PuppetV2", Box::pin(solved(url, hack09_puppet_v2::Exploit))),
        ("10 FreeRider", Box::pin(solved(url, hack10_free_rider::Exploit))),
        ("11 Backdoor", Box::pin(solved(url, hack11_backdoor::Exploit))),
        ("12 Climber", Box::pin(solved(url, hack12_climber::Exploit))),
        (
            "15 AbiSmuggling",
            Box::pin(solved(url, hack15_abi_smuggling::Exploit)),
        ),
        ("16 Shards", Box::pin(solved(url, hack16_shards::Exploit))),
        ("17 Withdrawal", Box::pin(solved(url, hack17_withdrawal::Exploit))),
    ];
    let mut failures = 0;
    for (name, case) in cases {
        match case.await {
            Ok(()) => eprintln!("SOLVED   {name}"),
            Err(error) => {
                failures += 1;
                eprintln!(
                    "UNSOLVED {name}: {}",
                    format!("{error:#}").lines().next().unwrap_or("")
                );
            }
        }
    }
    drop(chain);
    eprintln!("levels not solved by the current attacks: {failures}/15");
    Ok(())
}
