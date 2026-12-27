//! Damn Vulnerable DeFi — PuppetV2.
//!
//! Drain the PuppetV2Pool by manipulating the UniswapV2 price.

use crate::{Level, Roles, to_ether};
use alloy::{primitives::Address, primitives::U256, sol};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    DamnValuableToken,
    "../lib/damn-vulnerable-defi/out/DamnValuableToken.sol/DamnValuableToken.json"
);
sol!(
    #[sol(rpc)]
    WETH,
    "../lib/damn-vulnerable-defi/out/WETH.sol/WETH.json"
);
sol!(
    #[sol(rpc)]
    PuppetV2Pool,
    "../lib/damn-vulnerable-defi/out/PuppetV2Pool.sol/PuppetV2Pool.json"
);
sol!(
    #[sol(rpc)]
    UniswapV2Factory,
    "../lib/damn-vulnerable-defi/out/IUniswapV2Factory.sol/IUniswapV2Factory.json"
);
sol!(
    #[sol(rpc)]
    UniswapV2Router02,
    "../lib/damn-vulnerable-defi/out/IUniswapV2Router02.sol/IUniswapV2Router02.json"
);

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
    pub token: Address,
    /// The designated recovery account.
    pub recovery: Address,
    /// The WETH token the pool takes collateral in, and the router that
    /// trades it against the reward token. Absent from older boards.
    #[serde(default)]
    pub weth: Address,
    #[serde(default)]
    pub router: Address,
}

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "PuppetV2"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        Ok(ctfs.ethereum.damn_vulnerable_defi.puppet_v2.clone())
    }

    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let deployer = &roles.deployer;
        let offender = &roles.offender;
        let provider = roles.provider();

        println!("Deploying the PuppetV2 challenge...");

        let token = DamnValuableToken::deploy(provider).await?;
        let weth = WETH::deploy(provider).await?;

        // Pinned UniswapV2 bytecode via raw creation txs (deployCode
        // equivalent); bindings cover the typed calls.
        let (factory_address, router_address) =
            crate::uniswap::deploy_v2(roles, *weth.address()).await?;
        let factory = UniswapV2Factory::new(factory_address, provider.clone());
        let router = UniswapV2Router02::new(router_address, provider.clone());

        // Add liquidity: 100 token + 10 WETH
        token
            .approve(router_address, to_ether(100))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;
        router
            .addLiquidityETH(
                *token.address(),
                to_ether(100),
                U256::ZERO,
                U256::ZERO,
                deployer.address(),
                U256::MAX,
            )
            .value(to_ether(10))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;

        let pair =
            factory.getPair(*token.address(), *weth.address()).call().await?;

        // Deploy lending pool
        let pool = PuppetV2Pool::deploy(
            provider,
            *weth.address(),
            *token.address(),
            pair,
            factory_address,
        )
        .await?;

        // Fund pool + offender
        token
            .transfer(*pool.address(), to_ether(1_000_000))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;
        token
            .transfer(offender.address(), to_ether(10_000))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;

        Ok(Target {
            address: *pool.address(),
            token: *token.address(),
            recovery: super::recovery_account("puppet_v2"),
            weth: *weth.address(),
            router: router_address,
        })
    }

    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        let provider = roles.provider();
        let token = DamnValuableToken::new(self.token, provider.clone());

        // Upstream: the pool is empty and the recovery account holds the
        // entire initial pool balance.
        Ok(token.balanceOf(self.address).call().await? == U256::ZERO
            && token.balanceOf(self.recovery).call().await?
                == to_ether(1_000_000))
    }
}
