//! Paradigm CTF 2023 — Suspicious Charity.
//!
//! Drain the charity router.

use crate::{Level, Roles};
use alloy::{
    primitives::{Address, U256},
    sol,
};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    Router,
    "../lib/paradigm-ctf-2023/suspicious-charity/challenge/project/out/Router.sol/Router.json"
);

sol!(
    #[sol(rpc)]
    Challenge,
    "../lib/paradigm-ctf-2023/suspicious-charity/challenge/project/out/Challenge.sol/Challenge.json"
);

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
}

/// Sum of the `Donated` amounts a player has accrued, read from the charity's
/// `Donated(user, token, amount)` logs. Mirrors upstream's watcher, which
/// counts a player solved once this exceeds 1e26.
fn donated_total(logs: &[alloy::primitives::LogData]) -> U256 {
    logs.iter()
        .filter_map(|log| {
            // `amount` is the only non-indexed parameter: the first 32-byte word.
            log.data
                .get(0..32)
                .and_then(|word| word.try_into().ok())
                .map(U256::from_be_bytes::<32>)
        })
        .sum()
}

/// The player's total donations must exceed this to count as solved, as in
/// upstream's watcher.
const DONATION_GOAL: U256 =
    U256::from_limbs([0xDCC8_0CD2_E400_0000, 0x0052_B7D2, 0, 0]);

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "Suspicious Charity"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        let address = ctfs
            .ethereum
            .paradigm_2023
            .suspicious_charity
            .ok_or_else(|| eyre::eyre!("level not yet deployed"))?
            .address;
        Ok(Target { address })
    }

    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let provider = roles.provider();

        // Mirror the upstream Deploy script: Router then Challenge(router).
        let router = Router::deploy(provider).await?;
        let contract = Challenge::deploy(provider, *router.address()).await?;

        Ok(Target { address: *contract.address() })
    }

    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        use alloy::providers::Provider as _;

        let provider = roles.provider();
        let contract = Challenge::new(self.address, provider.clone());
        let router =
            Router::new(contract.ROUTER().call().await?, provider.clone());
        let charity = router.flagCharity().call().await?;

        let filter = alloy::rpc::types::Filter::new()
            .address(charity)
            .event_signature(alloy::primitives::keccak256(
                "Donated(address,address,uint256)".as_bytes(),
            ))
            .topic1(roles.offender.address().into_word());
        let logs = provider.get_logs(&filter).await?;
        let data: Vec<alloy::primitives::LogData> =
            logs.into_iter().map(|log| log.inner.data).collect();
        Ok(donated_total(&data) > DONATION_GOAL)
    }
}

#[cfg(test)]
mod tests {
    use super::{DONATION_GOAL, donated_total};
    use alloy::primitives::{LogData, U256};

    fn donated(amount: U256) -> LogData {
        let mut data = Vec::with_capacity(32);
        data.extend_from_slice(&amount.to_be_bytes::<32>());
        LogData::new(vec![Default::default(); 3], data.into())
            .expect("three topics and 32 bytes of data")
    }

    #[test]
    fn donations_add_up_to_the_goal() {
        assert_eq!(
            DONATION_GOAL,
            U256::from(10u32).pow(U256::from(26)),
            "the goal is upstream's 1e26"
        );
        let half = DONATION_GOAL / U256::from(2);
        assert!(donated_total(&[donated(half)]) < DONATION_GOAL);
        assert_eq!(
            donated_total(&[donated(half), donated(half)]),
            DONATION_GOAL
        );
        let just_over = DONATION_GOAL - half + U256::from(1);
        assert!(
            donated_total(&[donated(half), donated(just_over)]) > DONATION_GOAL
        );
        assert_eq!(donated_total(&[]), U256::ZERO);
    }
}
