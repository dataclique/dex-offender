//! Ethernaut 34 — Bet House.
//!
//! Goal: Become a bettor in `BetHouse`, which uses a `Pool` and two `PoolToken`
//! contracts. Your offender account receives five deposit tokens at setup;
//! `isBettor(offender)` must become true.
//!
//! The level spans four contracts; all of them resolve from the
//! target: `target.contracts(provider)` returns the `BetHouse`, the
//! `Pool`, and the wrapped and deposit `PoolToken`s (exposed by the
//! public getters on `BetHouse` and `Pool`).
//!
//! https://github.com/OpenZeppelin/ethernaut/blob/d05643a/contracts/src/levels/BetHouse.sol

use async_trait::async_trait;
use ctf::ethereum::ethernaut::lvl34_bet_house::*;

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
        println!("BetHouse:     {}", contracts.bet_house);
        println!("Pool:         {}", contracts.pool);
        println!("wrappedToken: {}", contracts.wrapped_token);
        println!("depositToken: {}", contracts.deposit_token);

        // TODO: exploit the level.
        Ok(())
    }
}
