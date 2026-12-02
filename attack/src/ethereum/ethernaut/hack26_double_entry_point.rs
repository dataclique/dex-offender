//! Ethernaut 26 — DoubleEntryPoint.
//!
//! Goal: register a Forta detection bot for your offender account that
//! raises an alert when `CryptoVault` sweeps the legacy token — the
//! sweep must revert while the vault keeps a positive balance of
//! `DoubleEntryPoint` tokens.
//!
//! The level spans four contracts, and all of them resolve from the
//! target: `target.contracts(provider)` returns the `DoubleEntryPoint`
//! token, the `CryptoVault`, the legacy `LegacyToken` and the `Forta`
//! registry (the token's ABI exposes the other three).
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
        let contracts = target.contracts(offender.provider()).await?;

        println!("DoubleEntryPoint: {}", contracts.double_entry_point);
        println!("CryptoVault:      {}", contracts.crypto_vault);
        println!("LegacyToken:      {}", contracts.legacy_token);
        println!("Forta:            {}", contracts.forta);

        // TODO: exploit the level
        Ok(())
    }
}
