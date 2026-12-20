//! Paradigm CTF 2023 — Dropper.
//!
//! Claim the airdrop improperly.

use crate::{Level, Roles, to_ether};
use alloy::{
    primitives::{Address, U256},
    sol,
};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    Challenge,
    "../lib/paradigm-ctf-2023/dropper/challenge/project/out/Challenge.sol/Challenge.json"
);

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
}

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "Dropper"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        let address = ctfs
            .ethereum
            .paradigm_2023
            .dropper
            .ok_or_else(|| eyre::eyre!("level not yet deployed"))?
            .address;
        Ok(Target { address })
    }

    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let deployer = &roles.deployer;
        let provider = roles.provider();

        // Mirror the upstream Deploy script: bare deploy then fund the
        // escrow with 500 ether.
        let addr = Challenge::deploy_builder(provider)
            .from(deployer.address())
            .deploy()
            .await?;
        let contract = Challenge::new(addr, provider.clone());
        contract
            .deposit()
            .value(to_ether(500))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;

        Ok(Target { address: addr })
    }

    /// Solved once a `submit` lowered the gas score below its initial
    /// maximum; a fresh instance holds the maximum, which is unsolved.
    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        let provider = roles.provider();
        let contract = Challenge::new(self.address, provider.clone());

        let solved = contract.getScore().call().await? < U256::MAX;
        Ok(solved)
    }
}
