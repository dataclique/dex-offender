//! Every Paradigm level and Damn Vulnerable DeFi level that deploys without a
//! fork, but is not played by the runner, must deploy, check without error, and
//! start unsolved on an owned Anvil (never the player's node). The runner's own
//! levels are covered by `ethernaut_all_fresh` and `dvd_all_fresh`.

use ctf::{
    Level, Roles,
    ethereum::{
        damn_vulnerable_defi, paradigm_2021, paradigm_2022, paradigm_2023,
    },
};
use std::{
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    time::Duration,
};

/// Owned Anvil on an OS-assigned port; killed and reaped on drop.
struct OwnedAnvil {
    child: Child,
    port: u16,
}

impl OwnedAnvil {
    fn spawn() -> std::io::Result<Self> {
        let reservation = TcpListener::bind(("127.0.0.1", 0))?;
        let port = reservation.local_addr()?.port();
        drop(reservation);
        let child = Command::new("anvil")
            .args([
                "--port",
                &port.to_string(),
                "--code-size-limit",
                "50000",
                "--quiet",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Self { child, port })
    }

    fn wait_ready(&mut self) -> std::io::Result<()> {
        for _ in 0..100 {
            if let Some(status) = self.child.try_wait()? {
                return Err(std::io::Error::other(format!(
                    "owned Anvil exited: {status}"
                )));
            }
            if TcpStream::connect(("127.0.0.1", self.port)).is_ok() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err(std::io::Error::other("owned Anvil never became ready"))
    }

    fn stop(&mut self) -> std::io::Result<()> {
        if self.child.try_wait()?.is_none() {
            self.child.kill()?;
        }
        self.child.wait()?;
        Ok(())
    }
}

macro_rules! fresh_check {
    ($test_name:ident, $module:path) => {
        #[tokio::test]
        async fn $test_name() -> eyre::Result<()> {
            let mut anvil = OwnedAnvil::spawn()?;
            let result: eyre::Result<()> = async {
                anvil.wait_ready()?;
                let roles =
                    Roles::new(&format!("http://127.0.0.1:{}", anvil.port))?;
                let level = <$module as Level>::set_up(&roles)
                    .await
                    .map_err(|e| eyre::eyre!("set_up failed: {e:#}"))?;
                let solved = level
                    .check(&roles)
                    .await
                    .map_err(|e| eyre::eyre!("fresh check errored: {e:#}"))?;
                eyre::ensure!(!solved, "fresh deployment reports solved");
                Ok(())
            }
            .await;
            anvil.stop()?;
            result
        }
    };
}

// Damn Vulnerable DeFi: the one deployed level the runner does not play.
fresh_check!(withdrawal_fresh, damn_vulnerable_defi::withdrawal::Target);

// Paradigm 2021.
fresh_check!(p2021_hello_fresh, paradigm_2021::hello::Target);
fresh_check!(p2021_babyrev_fresh, paradigm_2021::babyrev::Target);
fresh_check!(p2021_babysandbox_fresh, paradigm_2021::babysandbox::Target);
fresh_check!(p2021_bank_fresh, paradigm_2021::bank::Target);
fresh_check!(p2021_bouncer_fresh, paradigm_2021::bouncer::Target);
fresh_check!(p2021_broker_fresh, paradigm_2021::broker::Target);
fresh_check!(p2021_farmer_fresh, paradigm_2021::farmer::Target);
fresh_check!(p2021_jop_fresh, paradigm_2021::jop::Target);
fresh_check!(p2021_lockbox_fresh, paradigm_2021::lockbox::Target);
fresh_check!(p2021_market_fresh, paradigm_2021::market::Target);
fresh_check!(p2021_rever_fresh, paradigm_2021::rever::Target);
fresh_check!(p2021_secure_fresh, paradigm_2021::secure::Target);
fresh_check!(p2021_swap_fresh, paradigm_2021::swap::Target);
fresh_check!(p2021_vault_fresh, paradigm_2021::vault::Target);
fresh_check!(
    p2021_yield_aggregator_fresh,
    paradigm_2021::yield_aggregator::Target
);

// Paradigm 2022: the seven that need no fork.
fresh_check!(
    p2022_fun_reversing_fresh,
    paradigm_2022::fun_reversing_challenge::Target
);
fresh_check!(p2022_just_in_time_fresh, paradigm_2022::just_in_time::Target);
fresh_check!(p2022_lockbox2_fresh, paradigm_2022::lockbox2::Target);
fresh_check!(p2022_merkledrop_fresh, paradigm_2022::merkledrop::Target);
fresh_check!(p2022_random_fresh, paradigm_2022::random::Target);
fresh_check!(p2022_sourcecode_fresh, paradigm_2022::sourcecode::Target);
fresh_check!(p2022_vanity_fresh, paradigm_2022::vanity::Target);

// Paradigm 2023. DoDon't, Grains of Sand, Skill Based Game and Hopping Into
// Place are fork-only: their constructors or checks read mainnet state, so
// they live in `fork_levels`.
// Black Sheep's bank is compiled from Huff by upstream at deploy time, which
// needs a compiler the flake does not ship, so the harness deploys the bank's
// recorded initcode. The test also requires the bank to hold the level's funds.
#[tokio::test]
async fn p2023_black_sheep_fresh() -> eyre::Result<()> {
    let mut anvil = OwnedAnvil::spawn()?;
    let result: eyre::Result<()> = async {
        anvil.wait_ready()?;
        let roles = Roles::new(&format!("http://127.0.0.1:{}", anvil.port))?;
        let level =
            <paradigm_2023::black_sheep::Target as Level>::set_up(&roles)
                .await
                .map_err(|e| eyre::eyre!("set_up failed: {e:#}"))?;
        let solved = level
            .check(&roles)
            .await
            .map_err(|e| eyre::eyre!("fresh check errored: {e:#}"))?;
        eyre::ensure!(!solved, "fresh deployment reports solved");
        eyre::ensure!(
            level.bank != alloy::primitives::Address::ZERO,
            "the bank must be a deployed contract, not the zero address"
        );
        let bank_balance = {
            use alloy::providers::Provider as _;
            roles.provider().get_balance(level.bank).await?
        };
        eyre::ensure!(
            bank_balance == ctf::to_ether(10),
            "the bank must hold 10 ether, holds {bank_balance} wei"
        );
        Ok(())
    }
    .await;
    anvil.stop()?;
    result
}
fresh_check!(
    p2023_cosmic_radiation_fresh,
    paradigm_2023::cosmic_radiation::Target
);
fresh_check!(p2023_dai_plus_plus_fresh, paradigm_2023::dai_plus_plus::Target);
fresh_check!(p2023_dragon_tyrant_fresh, paradigm_2023::dragon_tyrant::Target);
fresh_check!(p2023_dropper_fresh, paradigm_2023::dropper::Target);
fresh_check!(
    p2023_enterprise_blockchain_fresh,
    paradigm_2023::enterprise_blockchain::Target
);
fresh_check!(
    p2023_free_real_estate_fresh,
    paradigm_2023::free_real_estate::Target
);
fresh_check!(
    p2023_one_hundred_percent_fresh,
    paradigm_2023::one_hundred_percent::Target
);
fresh_check!(
    p2023_suspicious_charity_fresh,
    paradigm_2023::suspicious_charity::Target
);
