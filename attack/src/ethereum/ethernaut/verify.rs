//! Clanker completability verification: one owned-Anvil test per Ethernaut
//! level ahead of the owner's progress (they are at 17). Never merged to
//! master — solutions live only on this branch.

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

    fn wait_ready(&self) {
        for _ in 0..200 {
            if TcpStream::connect(("127.0.0.1", self.port)).is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    fn stop(&mut self) -> std::io::Result<()> {
        if self.child.try_wait()?.is_none() {
            self.child.kill()?;
        }
        self.child.wait()?;
        Ok(())
    }
}

/// Verify one level on a fresh owned chain: set up, require unsolved,
/// attack, require solved.
async fn verify<E: ctf::Exploit<Target = T>, T: ctf::Level>(
    label: &str,
    exploit: E,
) -> eyre::Result<()> {
    let mut anvil = OwnedAnvil::spawn()?;
    let result: eyre::Result<()> = async {
        anvil.wait_ready();
        let roles =
            ctf::Roles::new(&format!("http://127.0.0.1:{}", anvil.port))?;
        let target = T::set_up(&roles).await?;
        eyre::ensure!(
            !target.check(&roles).await?,
            "{label}: fresh level already solved"
        );
        exploit.attack(&target, &roles.offender).await?;
        eyre::ensure!(
            target.check(&roles).await?,
            "{label}: attack ran but level not solved"
        );
        println!("✓ {label} — completable");
        Ok(())
    }
    .await;
    anvil.stop()?;
    result
}

#[tokio::test]
async fn lvl17_recovery_is_completable() -> eyre::Result<()> {
    verify("Ethernaut 17 — Recovery", super::hack17_recovery::Exploit).await
}
