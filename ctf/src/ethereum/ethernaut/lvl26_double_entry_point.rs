//! Ethernaut 26 — DoubleEntryPoint.
//!
//! Goal: Register a Forta detection bot for your offender account that blocks a
//! legacy-token sweep from `CryptoVault` while preserving a positive vault
//! balance of `DoubleEntryPoint` tokens.
//!
//! https://github.com/OpenZeppelin/ethernaut/blob/d05643a/contracts/src/levels/DoubleEntryPoint.sol

use crate::{Level, Roles, roles::ProviderT, to_ether};
use alloy::{primitives::Address, primitives::U256, sol};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    DoubleEntryPoint,
    "../lib/ethernaut/contracts/out/DoubleEntryPoint.sol/DoubleEntryPoint.json"
);

sol!(
    #[sol(rpc)]
    LegacyToken,
    "../lib/ethernaut/contracts/out/DoubleEntryPoint.sol/LegacyToken.json"
);

sol!(
    #[sol(rpc)]
    CryptoVault,
    "../lib/ethernaut/contracts/out/DoubleEntryPoint.sol/CryptoVault.json"
);

sol!(
    #[sol(rpc)]
    Forta,
    "../lib/ethernaut/contracts/out/DoubleEntryPoint.sol/Forta.json"
);

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
}

/// The four contracts the level spans, resolved from the deployed
/// `DoubleEntryPoint` instance.
#[derive(Debug, Clone, PartialEq)]
pub struct Contracts {
    /// The `DoubleEntryPoint` token — the level entry contract.
    pub double_entry_point: Address,
    /// The `CryptoVault` holding the underlying and legacy tokens.
    pub crypto_vault: Address,
    /// The legacy `LegacyToken` whose sweep must revert.
    pub legacy_token: Address,
    /// The `Forta` registry that must run the player's detection bot.
    pub forta: Address,
}

impl Target {
    /// Resolve every level contract from the instance: the token keeps
    /// `cryptoVault()`, `forta()` and `delegatedFrom()` on its ABI, so
    /// the whole level hangs off `Target::address`.
    pub async fn contracts(
        &self,
        provider: &std::sync::Arc<ProviderT>,
    ) -> eyre::Result<Contracts> {
        let token = DoubleEntryPoint::new(self.address, provider.clone());
        let crypto_vault = token.cryptoVault().call().await?;
        let forta = token.forta().call().await?;
        let legacy_token = token.delegatedFrom().call().await?;
        Ok(Contracts {
            double_entry_point: self.address,
            crypto_vault,
            legacy_token,
            forta,
        })
    }
}

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "DoubleEntryPoint"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        let address = ctfs.ethereum.ethernaut.level26.address;
        Ok(Target { address })
    }

    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let deployer = &roles.deployer;
        let offender = &roles.offender;
        let provider = roles.provider();

        // Mirror DoubleEntryPointFactory.createInstance.
        let old_token = LegacyToken::deploy(provider).await?;
        let forta = Forta::deploy(provider).await?;
        let vault = CryptoVault::deploy(provider, offender.address()).await?;
        let new_token = DoubleEntryPoint::deploy(
            provider,
            *old_token.address(),
            *vault.address(),
            *forta.address(),
            offender.address(),
        )
        .await?;

        vault
            .setUnderlying(*new_token.address())
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;
        old_token
            .delegateToNewContract(*new_token.address())
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;
        old_token
            .mint(*vault.address(), to_ether(100))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;

        println!("Deployed the DoubleEntryPoint at {}", new_token.address());
        Ok(Target { address: *new_token.address() })
    }

    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        let provider = roles.provider();
        let contracts = self.contracts(provider).await?;
        let token = DoubleEntryPoint::new(self.address, provider.clone());

        // Mirror validateInstance: solved when the player set a Forta
        // detection bot and sweeping the legacy token still reverts
        // (raised alert) while the vault keeps its balance.
        let forta = Forta::new(contracts.forta, provider.clone());
        let bot =
            forta.usersDetectionBots(roles.offender.address()).call().await?;
        if bot == Address::ZERO {
            return Ok(false);
        }

        // Try sweeping the legacy (delegated-from) token: the alert raised by
        // the player's bot must make the sweep revert.
        let vault = CryptoVault::new(contracts.crypto_vault, provider.clone());
        let sweep = vault
            .sweepToken(contracts.legacy_token)
            .from(roles.offender.address())
            .send()
            .await;
        let reverted = sweep.is_err();
        let balance = token.balanceOf(contracts.crypto_vault).call().await?;
        Ok(reverted && balance > U256::ZERO)
    }
}
