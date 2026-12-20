//! Focused fork deployment verification for the fork-gated DVD levels.
//!
//! Requires FORK_URL (and optionally FORK_BLOCK) in the environment. Without
//! FORK_URL the tests fail; a missing fork is never reported as a pass.
//!
//! Curvy Puppet forks at block 20190356 and needs historical state that
//! deep. On 2026-12-08 six free public endpoints did not serve it: 1rpc
//! reported the historical state unavailable, flashbots reported insufficient
//! changesets (available from 26579738), drpc and merkle rate-limited the
//! request, blockpi required an API key, and publicnode's Anvil did not start
//! at that block. On 2026-12-09 `https://eth-mainnet.public.blastapi.io`
//! served that block and the test passed. Free endpoints rate-limit several
//! concurrent Anvils, so run this suite with `-- --test-threads=1`.
//!
//! FreeRider needs no fork, but the practice Anvil runs on one: on mainnet
//! the well-known Anvil accounts hold code, and its marketplace mints NFTs
//! to the deployer with a receiver check, so the accounts must be plain.

use std::time::Duration;

use ctf::{
    Level as _, Roles,
    ethereum::damn_vulnerable_defi::{curvy_puppet, puppet_v3},
};

fn wait_for_port(port: u16) {
    let addr = format!("127.0.0.1:{port}");
    for _ in 0..200 {
        if std::net::TcpStream::connect(&addr).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    panic!("anvil did not open {port}");
}

#[tokio::test]
async fn deploys_puppet_v3_on_fork() {
    let fork_url = std::env::var("FORK_URL").expect(
        "FORK_URL must name a mainnet RPC to fork; this test cannot run without one",
    );
    let mut anvil = std::process::Command::new("anvil");
    anvil
        .args(["--port", "8906", "--fork-url", &fork_url])
        // Our harness artifacts are compiled with a modern solc (PUSH0+);
        // run the fork with a modern spec over the historical state.
        .arg("--hardfork")
        .arg("cancun")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    if let Ok(block) = std::env::var("FORK_BLOCK")
        && !block.is_empty()
    {
        anvil.args(["--fork-block-number", &block]);
    }
    let mut anvil = anvil.spawn().expect("spawn anvil");
    wait_for_port(8906);

    let result = {
        let roles = Roles::new("http://127.0.0.1:8906").expect("roles");
        puppet_v3::Target::set_up(&roles).await
    };

    anvil.kill().expect("kill anvil");
    anvil.wait().expect("wait anvil");

    let target = result.expect("puppet v3 fork deployment");
    println!("puppet_v3 deployed at {}", target.address);
    assert_ne!(
        target.address,
        alloy::primitives::Address::ZERO,
        "puppet v3 address must be real"
    );
}

#[tokio::test]
async fn deploys_curvy_puppet_on_fork() {
    let fork_url = std::env::var("FORK_URL").expect(
        "FORK_URL must name a mainnet RPC to fork; this test cannot run without one",
    );
    let mut anvil = std::process::Command::new("anvil");
    anvil
        .args([
            "--port",
            "8908",
            "--fork-url",
            &fork_url,
            "--fork-block-number",
            "20190356",
        ])
        .arg("--hardfork")
        .arg("cancun")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut anvil = anvil.spawn().expect("spawn anvil");
    wait_for_port(8908);

    let result = {
        let roles = Roles::new("http://127.0.0.1:8908").expect("roles");
        curvy_puppet::Target::set_up(&roles).await
    };

    anvil.kill().expect("kill anvil");
    anvil.wait().expect("wait anvil");

    let target = result.expect("curvy puppet fork deployment");
    println!("curvy_puppet deployed at {}", target.address);
    assert_ne!(
        target.address,
        alloy::primitives::Address::ZERO,
        "curvy puppet address must be real"
    );
}

/// The two Paradigm 2023 levels whose constructors or checks read mainnet
/// state: on a fork of the latest state each must deploy and report unsolved.
#[tokio::test]
async fn deploys_dodont_and_grains_of_sand_unsolved_on_fork() {
    use ctf::{
        Level as _,
        ethereum::paradigm_2023::{
            dodont, grains_of_sand, hopping_into_place, skill_based_game,
        },
    };

    let fork_url = std::env::var("FORK_URL").expect(
        "FORK_URL must name a mainnet RPC to fork; this test cannot run without one",
    );
    let mut anvil = std::process::Command::new("anvil")
        .args([
            "--port",
            "8907",
            "--fork-url",
            &fork_url,
            "--hardfork",
            "cancun",
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawn anvil");
    wait_for_port(8907);

    let roles = Roles::new("http://127.0.0.1:8907").expect("roles");
    use alloy::providers::Provider as _;
    // The setup must produce a real DVM that holds WETH; the stub left the
    // DVM at the zero address and read as unsolved only by accident.
    alloy::sol! {
        #[sol(rpc)]
        interface DodontChallenge {
            function dvm() external view returns (address);
        }
        #[sol(rpc)]
        interface IERC20 {
            function balanceOf(address owner) external view returns (uint256);
        }
    }
    let provider = roles.provider();
    let result = {
        async {
            let dodont = dodont::Target::set_up(&roles).await?;
            let grains = grains_of_sand::Target::set_up(&roles).await?;
            let dodont_solved = dodont.check(&roles).await?;
            let grains_solved = grains.check(&roles).await?;

            let challenge =
                DodontChallenge::new(dodont.address, provider.clone());
            let dvm = challenge.dvm().call().await?;
            let weth = IERC20::new(dodont::WETH, provider.clone());
            let dvm_weth = weth.balanceOf(dvm).call().await?;
            let skill = skill_based_game::Target::set_up(&roles).await?;
            let skill_solved = skill.check(&roles).await?;
            let blackjack_balance =
                provider.get_balance(skill.blackjack).await?;
            let hopping = hopping_into_place::Target::set_up(&roles).await?;
            let hopping_solved = hopping.check(&roles).await?;
            Ok::<_, eyre::Report>((
                dodont_solved,
                grains_solved,
                dvm,
                dvm_weth,
                skill_solved,
                skill.blackjack,
                blackjack_balance,
                hopping_solved,
                hopping.bridge,
            ))
        }
        .await
    };

    anvil.kill().expect("kill anvil");
    anvil.wait().expect("wait anvil");

    let (
        dodont_solved,
        grains_solved,
        dvm,
        dvm_weth,
        skill_solved,
        blackjack,
        blackjack_balance,
        hopping_solved,
        bridge,
    ) = result.expect(
        "fork deployment of dodont, grains of sand, skill based game, hopping into place",
    );
    assert!(!dodont_solved, "dodont must start unsolved");
    assert!(!grains_solved, "grains of sand must start unsolved");
    assert!(!skill_solved, "skill based game must start unsolved");
    assert_ne!(
        dvm,
        alloy::primitives::Address::ZERO,
        "dodont setup must deploy a real DVM"
    );
    assert!(
        dvm_weth > alloy::primitives::U256::ZERO,
        "the DVM must hold WETH for the level to be solvable"
    );
    assert_ne!(
        blackjack,
        alloy::primitives::Address::ZERO,
        "skill based game setup must point at the real blackjack contract"
    );
    assert!(
        blackjack_balance > alloy::primitives::U256::ZERO,
        "the blackjack contract must hold ether for the level to be solvable"
    );
    assert!(!hopping_solved, "hopping into place must start unsolved");
    assert_ne!(
        bridge,
        alloy::primitives::Address::ZERO,
        "hopping into place setup must point at the real bridge"
    );
}

#[tokio::test]
async fn deploys_free_rider_on_fork_once_dev_accounts_are_plain() {
    let fork_url = std::env::var("FORK_URL").expect(
        "FORK_URL must name a mainnet RPC to fork; this test cannot run without one",
    );
    let mut anvil = std::process::Command::new("anvil");
    anvil
        .args(["--port", "8917", "--fork-url", &fork_url])
        .arg("--hardfork")
        .arg("cancun")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut anvil = anvil.spawn().expect("spawn anvil");
    wait_for_port(8917);

    let roles = Roles::new("http://127.0.0.1:8917").expect("roles");
    let result = async {
        let cleared = Roles::clear_dev_account_code(&roles).await?;
        assert_eq!(
            cleared.len(),
            3,
            "mainnet gives all three well-known Anvil accounts code"
        );
        let again = Roles::clear_dev_account_code(&roles).await?;
        assert!(again.is_empty(), "clearing twice must change nothing");
        ctf::ethereum::damn_vulnerable_defi::free_rider::Target::set_up(&roles)
            .await
    }
    .await;

    anvil.kill().expect("kill anvil");
    anvil.wait().expect("wait anvil");

    let target = result.expect("free rider fork deployment");
    assert_ne!(target.address, alloy::primitives::Address::ZERO);
}
