//! Ethernaut 31 — Stake.
//!
//! Goal: Leave `Stake` with nonzero Ether and `totalStaked` greater than that
//! balance. Your offender account must be recorded in `Stakers` but have zero
//! `UserStake`.
//!
//! The level spans two contracts; both resolve from the target:
//! `target.contracts(provider)` returns the `Stake` contract and the
//! `WETH` token (exposed by `Stake`'s public getter).
//!
//! https://github.com/OpenZeppelin/ethernaut/blob/d05643a/contracts/src/levels/Stake.sol
//!
//! DummyWETH creation and the complete success predicate:
//! https://github.com/OpenZeppelin/ethernaut/blob/d05643a/contracts/src/levels/StakeFactory.sol

use async_trait::async_trait;
use ctf::ethereum::ethernaut::lvl31_stake::*;

pub struct Exploit;

#[async_trait]
impl ctf::Exploit for Exploit {
    type Target = Target;

    async fn attack(
        self,
        target: &Self::Target,
        offender: &ctf::Actor,
    ) -> eyre::Result<()> {
        let contracts = target.contracts(offender.provider()).await?;
        println!("Stake: {}", contracts.stake);
        println!("WETH:  {}", contracts.weth);

        // TODO: exploit the level.
        Ok(())
    }
}
