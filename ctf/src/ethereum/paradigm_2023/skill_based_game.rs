//! Paradigm CTF 2023 — Skill Based Game.
//!
//! Beat the blackjack game.

use crate::{Level, Roles, to_ether};
use alloy::{
    primitives::{Address, address},
    sol,
};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    Challenge,
    "../lib/paradigm-ctf-2023/skill-based-game/challenge/project/out/Challenge.sol/Challenge.json"
);

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
    /// The canonical mainnet blackjack contract the challenge watches.
    pub blackjack: Address,
}

/// Canonical mainnet blackjack contract, funded by upstream's deploy script.
const BLACKJACK: Address = address!("A65D59708838581520511d98fB8b5d1F76A96cad");

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "Skill Based Game"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        let level = ctfs
            .ethereum
            .paradigm_2023
            .skill_based_game
            .ok_or_else(|| eyre::eyre!("level not yet deployed"))?;
        Ok(Target { address: level.address, blackjack: level.blackjack })
    }

    /// Mirror upstream's deploy script. Needs a mainnet fork: the blackjack
    /// contract is a canonical mainnet contract.
    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let deployer = &roles.deployer;
        let provider = roles.provider();

        println!("Deploying the Skill Based Game challenge...");
        deployer.transfer(BLACKJACK, to_ether(50)).await?;
        let contract = Challenge::deploy(provider, BLACKJACK).await?;

        Ok(Target { address: *contract.address(), blackjack: BLACKJACK })
    }

    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        let provider = roles.provider();
        let contract = Challenge::new(self.address, provider.clone());

        let solved = contract.isSolved().call().await?;
        Ok(solved)
    }
}
