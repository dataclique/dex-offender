//! Paradigm CTF 2023 — Dodont.
//!
//! Exploit the donation matching system.

use crate::{Level, Roles, to_ether};
use alloy::{
    primitives::{Address, U256, address},
    sol,
};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    Challenge,
    "../lib/paradigm-ctf-2023/dodont/challenge/project/out/Challenge.sol/Challenge.json"
);

sol!(
    #[sol(rpc)]
    QuoteToken,
    "../lib/paradigm-ctf-2023/dodont/challenge/project/out/Deploy.s.sol/QuoteToken.json"
);

sol! {
    #[sol(rpc)]
    interface IWeth {
        function deposit() external payable;
        function transfer(address to, uint256 amount) external returns (bool);
        function balanceOf(address owner) external view returns (uint256);
    }

    #[sol(rpc)]
    interface ICloneFactory {
        function clone(address template) external returns (address instance);
    }

    #[sol(rpc)]
    interface IDvm {
        function init(
            address maintainer,
            address baseTokenAddress,
            address quoteTokenAddress,
            uint256 lpFeeRate,
            address mtFeeRateModel,
            uint256 i,
            uint256 k,
            bool isOpenTWAP
        ) external;
        function buyShares(address to) external;
    }
}

/// Canonical mainnet WETH, read by the challenge's `isSolved`.
pub const WETH: Address = address!("C02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2");
/// Canonical mainnet clone factory used by upstream's deploy script.
const CLONE_FACTORY: Address =
    address!("5E5a7b76462E4BdF83Aa98795644281BdbA80B88");
/// Canonical mainnet DVM template cloned by upstream's deploy script.
const DVM_TEMPLATE: Address =
    address!("2BBD66fC4898242BDBD2583BBe1d76E8b8f71445");
/// Canonical mainnet fee-rate model passed to the DVM's `init`.
const MT_FEE_RATE_MODEL: Address =
    address!("5e84190a270333aCe5B9202a3F4ceBf11b81bB01");

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
}

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "Dodont"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        let address = ctfs
            .ethereum
            .paradigm_2023
            .dodont
            .ok_or_else(|| eyre::eyre!("level not yet deployed"))?
            .address;
        Ok(Target { address })
    }

    /// Mirror upstream's deploy script. Needs a mainnet fork: WETH, the clone
    /// factory, the DVM template and the fee-rate model are canonical
    /// mainnet contracts.
    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let deployer = &roles.deployer;
        let provider = roles.provider();

        println!("Deploying the Dodont challenge...");
        let weth = IWeth::new(WETH, provider.clone());
        weth.deposit()
            .value(to_ether(100))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;

        let quote_token = QuoteToken::deploy(provider.clone()).await?;

        let dvm = ICloneFactory::new(CLONE_FACTORY, provider.clone())
            .clone(DVM_TEMPLATE)
            .from(deployer.address())
            .call()
            .await?;
        let dvm = IDvm::new(dvm, provider.clone());
        dvm.init(
            deployer.address(),
            WETH,
            *quote_token.address(),
            U256::from(3_000_000_000_000_000u64),
            MT_FEE_RATE_MODEL,
            U256::from(1),
            U256::from(1_000_000_000_000_000_000u64),
            false,
        )
        .from(deployer.address())
        .send()
        .await?
        .watch()
        .await?;

        let weth_balance = weth.balanceOf(deployer.address()).call().await?;
        weth.transfer(*dvm.address(), weth_balance)
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;
        let quote_balance =
            quote_token.balanceOf(deployer.address()).call().await?;
        quote_token
            .transfer(*dvm.address(), quote_balance / U256::from(2))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;
        dvm.buyShares(deployer.address())
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;

        let contract = Challenge::deploy(provider, *dvm.address()).await?;

        Ok(Target { address: *contract.address() })
    }

    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        let provider = roles.provider();
        let contract = Challenge::new(self.address, provider.clone());

        let solved = contract.isSolved().call().await?;
        Ok(solved)
    }
}
