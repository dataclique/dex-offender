//! Ethernaut 34 — Bet House.
//!
//! Goal: Become a bettor in `BetHouse`, which uses a `Pool` and two `PoolToken`
//! contracts. Your offender account receives five deposit tokens at setup;
//! `isBettor(offender)` must become true.
//!
//! https://github.com/OpenZeppelin/ethernaut/blob/d05643a/contracts/src/levels/BetHouse.sol

use crate::{Level, Roles, roles::ProviderT};
use alloy::{primitives::Address, primitives::U256, sol};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    BetHouse,
    "../lib/ethernaut/contracts/out/BetHouse.sol/BetHouse.json"
);

sol!(
    #[sol(rpc)]
    Pool,
    "../lib/ethernaut/contracts/out/BetHouse.sol/Pool.json"
);

sol!(
    #[sol(rpc)]
    PoolToken,
    "../lib/ethernaut/contracts/out/BetHouse.sol/PoolToken.json"
);

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
}

/// The four contracts the level spans, resolved from the deployed
/// `BetHouse` instance.
#[derive(Debug, Clone, PartialEq)]
pub struct Contracts {
    /// The `BetHouse` game contract — the level entry.
    pub bet_house: Address,
    /// The `Pool` escrow that bets pay into.
    pub pool: Address,
    /// The wrapped `PoolToken` the pool awards.
    pub wrapped_token: Address,
    /// The deposit `PoolToken` the offender receives at setup.
    pub deposit_token: Address,
}

impl Target {
    /// Resolve the level contracts from the instance: `BetHouse` keeps
    /// a public `pool` getter, and `Pool` exposes both tokens.
    pub async fn contracts(
        &self,
        provider: &std::sync::Arc<ProviderT>,
    ) -> eyre::Result<Contracts> {
        let contract = BetHouse::new(self.address, provider.clone());
        let pool = contract.pool().call().await?;
        let pool_contract = Pool::new(pool, provider.clone());
        let wrapped_token = pool_contract.wrappedToken().call().await?;
        let deposit_token = pool_contract.depositToken().call().await?;
        Ok(Contracts {
            bet_house: self.address,
            pool,
            wrapped_token,
            deposit_token,
        })
    }
}

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "Bet House"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        let address = ctfs.ethereum.ethernaut.level34.address;
        Ok(Target { address })
    }

    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let deployer = &roles.deployer;
        let offender = &roles.offender;
        let provider = roles.provider();

        // Mirror BetHouseFactory.createInstance.
        let wrapped = PoolToken::deploy(
            provider,
            "PoolWrappedToken".into(),
            "PWT".into(),
        )
        .await?;
        let deposit = PoolToken::deploy(
            provider,
            "PoolDepositToken".into(),
            "PDT".into(),
        )
        .await?;
        let pool =
            Pool::deploy(provider, *wrapped.address(), *deposit.address())
                .await?;
        let contract = BetHouse::deploy(provider, *pool.address()).await?;

        deposit
            .mint(offender.address(), U256::from(5))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;
        wrapped
            .transferOwnership(*pool.address())
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;
        deposit
            .transferOwnership(*pool.address())
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;

        println!("Deployed the BetHouse at {}", contract.address());
        Ok(Target { address: *contract.address() })
    }

    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        let provider = roles.provider();
        let contract = BetHouse::new(self.address, provider.clone());

        let is_bettor =
            contract.isBettor(roles.offender.address()).call().await?;
        Ok(is_bettor)
    }
}
