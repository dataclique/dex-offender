//! Clanker verification: which Ethernaut levels are solvable, on a chain
//! this test deploys itself. Reports every level instead of stopping at the
//! first failure.

use alloy::providers::Provider as _;
use ctf::Exploit as _;
use std::{
    future::Future,
    path::PathBuf,
    pin::Pin,
    process::Stdio,
    time::{Duration, Instant},
};
use tokio::process::{Child, Command};

use attack::ethereum::ethernaut::{
    hack01_fallback, hack02_fallout, hack03_coin_flip, hack04_telephone,
    hack05_token, hack06_delegate, hack07_force, hack08_vault, hack09_king,
    hack10_reentrancy, hack11_elevator, hack12_privacy, hack13_gatekeeper_one,
    hack14_gatekeeper_two, hack15_naught_coin, hack16_preservation,
    hack17_recovery, hack18_magic_number, hack19_alien_codex, hack20_denial,
    hack21_shop, hack22_dex, hack23_dex_two, hack24_puzzle_wallet,
    hack25_motorbike, hack26_double_entry_point, hack27_good_samaritan,
    hack28_gatekeeper_three,
};

struct Practice {
    _anvil: Child,
    _scratch: tempfile::TempDir,
    url: String,
    previous_cwd: PathBuf,
}

impl Drop for Practice {
    fn drop(&mut self) {
        let _ = std::env::set_current_dir(&self.previous_cwd);
    }
}

async fn practice() -> eyre::Result<Practice> {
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
    let practice = Practice {
        _anvil: anvil,
        _scratch: scratch,
        url,
        previous_cwd: std::env::current_dir()?,
    };
    std::env::set_current_dir(practice._scratch.path())?;
    Ok(practice)
}

async fn solved<E: ctf::Exploit>(url: &str, exploit: E) -> eyre::Result<()> {
    ctf::check_exploit(&ctf::Roles::new(url)?, exploit).await
}

#[tokio::test]
async fn which_ethernaut_levels_are_solvable() -> eyre::Result<()> {
    let practice = practice().await?;
    let url = practice.url.as_str();
    // Attacks build their own roles through the runner's override.
    unsafe { std::env::set_var("ATTACK_RPC_URL", url) };
    let cases: Vec<(
        &str,
        Pin<Box<dyn Future<Output = eyre::Result<()>> + Send>>,
    )> = vec![
        ("01 Fallback", Box::pin(solved(url, hack01_fallback::Exploit))),
        ("02 Fallout", Box::pin(solved(url, hack02_fallout::Exploit))),
        ("03 CoinFlip", Box::pin(solved(url, hack03_coin_flip::Exploit))),
        ("04 Telephone", Box::pin(solved(url, hack04_telephone::Exploit))),
        ("05 Token", Box::pin(solved(url, hack05_token::Exploit))),
        ("06 Delegation", Box::pin(solved(url, hack06_delegate::Exploit))),
        ("07 Force", Box::pin(solved(url, hack07_force::Exploit))),
        ("08 Vault", Box::pin(solved(url, hack08_vault::Exploit))),
        ("09 King", Box::pin(solved(url, hack09_king::Exploit))),
        ("10 Reentrance", Box::pin(solved(url, hack10_reentrancy::Exploit))),
        ("11 Elevator", Box::pin(solved(url, hack11_elevator::Exploit))),
        ("12 Privacy", Box::pin(solved(url, hack12_privacy::Exploit))),
        (
            "13 GatekeeperOne",
            Box::pin(solved(url, hack13_gatekeeper_one::Exploit)),
        ),
        (
            "14 GatekeeperTwo",
            Box::pin(solved(url, hack14_gatekeeper_two::Exploit)),
        ),
        ("15 NaughtCoin", Box::pin(solved(url, hack15_naught_coin::Exploit))),
        (
            "16 Preservation",
            Box::pin(solved(url, hack16_preservation::Exploit)),
        ),
        ("17 Recovery", Box::pin(solved(url, hack17_recovery::Exploit))),
        ("18 MagicNumber", Box::pin(solved(url, hack18_magic_number::Exploit))),
        ("19 AlienCodex", Box::pin(solved(url, hack19_alien_codex::Exploit))),
        ("20 Denial", Box::pin(solved(url, hack20_denial::Exploit))),
        ("21 Shop", Box::pin(solved(url, hack21_shop::Exploit))),
        ("22 Dex", Box::pin(solved(url, hack22_dex::Exploit))),
        ("23 DexTwo", Box::pin(solved(url, hack23_dex_two::Exploit))),
        (
            "24 PuzzleWallet",
            Box::pin(solved(url, hack24_puzzle_wallet::Exploit)),
        ),
        ("25 Motorbike", Box::pin(solved(url, hack25_motorbike::Exploit))),
        (
            "26 DoubleEntryPoint",
            Box::pin(solved(url, hack26_double_entry_point::Exploit)),
        ),
        (
            "27 GoodSamaritan",
            Box::pin(solved(url, hack27_good_samaritan::Exploit)),
        ),
        (
            "28 GatekeeperThree",
            Box::pin(solved(url, hack28_gatekeeper_three::Exploit)),
        ),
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
    drop(practice);
    eprintln!("levels not solved by the current attacks: {failures}/37");
    Ok(())
}
