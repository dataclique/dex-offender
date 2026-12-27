//! Damn Vulnerable DeFi — Naive Receiver.
//!
//! Drain all WETH from the pool and the flash loan receiver in ≤2 txs.

use crate::{Level, Roles, to_ether};
use alloy::{primitives::Address, primitives::U256, providers::Provider, sol};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    WETH,
    "../lib/damn-vulnerable-defi/out/WETH.sol/WETH.json"
);
sol!(
    #[sol(rpc)]
    BasicForwarder,
    "../lib/damn-vulnerable-defi/out/BasicForwarder.sol/BasicForwarder.json"
);
sol!(
    #[sol(rpc)]
    NaiveReceiverPool,
    "../lib/damn-vulnerable-defi/out/NaiveReceiverPool.sol/NaiveReceiverPool.json"
);
sol!(
    #[sol(rpc)]
    FlashLoanReceiver,
    "../lib/damn-vulnerable-defi/out/FlashLoanReceiver.sol/FlashLoanReceiver.json"
);

pub const WETH_IN_POOL: u64 = 1000;
pub const WETH_IN_RECEIVER: u64 = 10;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
    pub receiver: Address,
    /// The designated recovery account.
    pub recovery: Address,
}

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "Naive Receiver"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        Ok(ctfs.ethereum.damn_vulnerable_defi.naive_receiver.clone())
    }

    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let deployer = &roles.deployer;
        let provider = roles.provider();

        println!("Deploying the Naive Receiver challenge...");

        let weth = WETH::deploy(provider).await?;
        let forwarder = BasicForwarder::deploy(provider).await?;

        let pool_addr = NaiveReceiverPool::deploy_builder(
            provider,
            *forwarder.address(),
            *weth.address(),
            deployer.address(),
        )
        .value(to_ether(WETH_IN_POOL))
        .from(deployer.address())
        .deploy()
        .await?;

        let receiver = FlashLoanReceiver::deploy(provider, pool_addr).await?;

        // Fund the receiver with WETH
        weth.deposit()
            .value(to_ether(WETH_IN_RECEIVER))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;
        weth.transfer(*receiver.address(), to_ether(WETH_IN_RECEIVER))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;

        Ok(Target {
            address: pool_addr,
            receiver: *receiver.address(),
            recovery: super::recovery_account("naive_receiver"),
        })
    }

    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        let offender = &roles.offender;
        let provider = roles.provider();
        let pool = NaiveReceiverPool::new(self.address, provider.clone());

        let weth_addr = pool.weth().call().await?;
        let weth = WETH::new(weth_addr, provider.clone());

        // Upstream: the player used at most two transactions; the pool and
        // receiver are empty and the recovery account holds everything.
        let pool_balance = weth.balanceOf(self.address).call().await?;
        let receiver_balance = weth.balanceOf(self.receiver).call().await;
        let receiver_empty = match receiver_balance {
            Ok(b) => b == U256::ZERO,
            Err(_) => true, // receiver self-destructed
        };
        let nonce = provider.get_transaction_count(offender.address()).await?;
        Ok(pool_balance == U256::ZERO
            && receiver_empty
            && nonce <= 2
            && weth.balanceOf(self.recovery).call().await?
                == to_ether(WETH_IN_POOL + WETH_IN_RECEIVER))
    }
}
