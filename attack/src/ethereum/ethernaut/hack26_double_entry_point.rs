//! Ethernaut 26 — DoubleEntryPoint.
//!
//! Goal: register a Forta detection bot for your offender account that
//! raises an alert when `CryptoVault` sweeps the legacy token — the
//! sweep must revert while the vault keeps a positive balance of
//! `DoubleEntryPoint` tokens.
//!
//! The target holds the `DoubleEntryPoint` instance; the
//! `CryptoVault`, the `Forta` registry and the legacy token hang off
//! its public getters.
//!
//! https://github.com/OpenZeppelin/ethernaut/blob/d05643a/contracts/src/levels/DoubleEntryPoint.sol

use alloy::primitives::U256;
use async_trait::async_trait;
use ctf::Actor;
use ctf::ethereum::ethernaut::lvl26_double_entry_point::*;

pub struct Exploit;

alloy::sol!(
    #[sol(rpc)]
    ExploitBot,
    "out/DoubleEntryPointExploit.sol/ExploitBot.json"
);

#[async_trait]
impl ctf::Exploit for Exploit {
    type Target = Target;

    async fn attack(
        self,
        target: &Self::Target,
        offender: &Actor,
    ) -> eyre::Result<()> {
        let dep_token = DoubleEntryPoint::new(
            target.double_entry_point,
            offender.provider(),
        );

        let legacy_addr = dep_token.delegatedFrom().call().await?;
        let vault_addr = dep_token.cryptoVault().call().await?;
        println!("Legacy: {legacy_addr}; vault: {vault_addr}");

        let legacy = LegacyToken::new(legacy_addr, offender.provider());
        let legacy_vault_balance = legacy.balanceOf(vault_addr).call().await?;
        let dep_vault_balance = dep_token.balanceOf(vault_addr).call().await?;
        println!(
            "Legacy balance: {legacy_vault_balance}; DEP balance: {dep_vault_balance}"
        );

        let legacy_offender_balance =
            legacy.balanceOf(offender.address()).call().await?;
        let dep_offender_balance =
            dep_token.balanceOf(offender.address()).call().await?;
        println!(
            "Offender legacy: {legacy_offender_balance}; offender DEP: {dep_offender_balance}"
        );

        println!("Deploying the detection bot...");
        let bot = ExploitBot::deploy(offender.provider()).await?;

        let forta = dep_token.forta().call().await?;
        let forta = Forta::new(forta, offender.provider());

        println!("Setting the detection bot...");
        forta.setDetectionBot(*bot.address()).send().await?.watch().await?;

        if dep_vault_balance == U256::ZERO {
            println!("Sending the vault some tokens..");
            dep_token
                .transfer(vault_addr, dep_offender_balance)
                .send()
                .await?
                .watch()
                .await?;
        }

        Ok(())
    }
}
