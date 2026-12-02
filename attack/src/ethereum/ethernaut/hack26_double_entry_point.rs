//! Ethernaut 26 — DoubleEntryPoint.
//!
//! Goal: register a Forta detection bot for your offender account that
//! raises an alert when `CryptoVault` sweeps the legacy token — the
//! sweep must revert while the vault keeps a positive balance of
//! `DoubleEntryPoint` tokens.
//!
//! The target holds exactly what the upstream factory hands the
//! player: the `DoubleEntryPoint` instance. The `CryptoVault`, the
//! `Forta` registry and the legacy token are all exposed by the
//! instance's public getters.
//!
//! https://github.com/OpenZeppelin/ethernaut/blob/d05643a/contracts/src/levels/DoubleEntryPoint.sol

use async_trait::async_trait;
use ctf::Actor;
use ctf::ethereum::ethernaut::lvl26_double_entry_point::*;

pub struct Exploit;

#[async_trait]
impl ctf::Exploit for Exploit {
    type Target = Target;

    async fn attack(
        self,
        target: &Self::Target,
        offender: &Actor,
    ) -> eyre::Result<()> {
        // TODO: exploit the level
        let _ = (target, offender);
        Ok(())
    }
}
