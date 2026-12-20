//! Every Damn Vulnerable DeFi level playable without a fork, and the Paradigm
//! 2023 level, must deploy, check without error, and start unsolved on an
//! owned Anvil (never the player's node). Fork-only levels are covered by the
//! fork tests; the levels with dedicated state assertions are covered in
//! `dvd_fresh_checks`.

use ctf::{
    Level, Roles,
    ethereum::{damn_vulnerable_defi, paradigm_2023},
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
            .args(["--port", &port.to_string(), "--quiet"])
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

fresh_check!(unstoppable_fresh, damn_vulnerable_defi::unstoppable::Target);
fresh_check!(
    naive_receiver_fresh,
    damn_vulnerable_defi::naive_receiver::Target
);
fresh_check!(truster_fresh, damn_vulnerable_defi::truster::Target);
fresh_check!(side_entrance_fresh, damn_vulnerable_defi::side_entrance::Target);
fresh_check!(selfie_fresh, damn_vulnerable_defi::selfie::Target);
fresh_check!(compromised_fresh, damn_vulnerable_defi::compromised::Target);
fresh_check!(puppet_v2_fresh, damn_vulnerable_defi::puppet_v2::Target);
fresh_check!(climber_fresh, damn_vulnerable_defi::climber::Target);
fresh_check!(abi_smuggling_fresh, damn_vulnerable_defi::abi_smuggling::Target);
fresh_check!(wallet_mining_fresh, damn_vulnerable_defi::wallet_mining::Target);
fresh_check!(hello_world_fresh, paradigm_2023::hello_world::Target);
