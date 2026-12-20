//! Paradigm CTF 2023 — Hopping Into Place.
//!
//! Manipulate the bridge to solve.

use crate::{Level, Roles, to_ether};
use alloy::{
    primitives::{Address, U256, address},
    sol,
};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    Challenge,
    "../lib/paradigm-ctf-2023/hopping-into-place/challenge/project/out/Challenge.sol/Challenge.json"
);

sol! {
    #[sol(rpc)]
    interface IBridge {
        function governance() external view returns (address);
        function sendToL2(
            uint256 chainId,
            address recipient,
            uint256 amount,
            uint256 amountOutMin,
            uint256 deadline,
            address relayer,
            uint256 relayerFee
        ) external payable;
        function setGovernance(address) external;
    }
}

/// Canonical mainnet bridge, used by upstream's deploy script and read by the
/// challenge's `isSolved`.
const BRIDGE: Address = address!("b8901acB165ed027E32754E0FFe830802919727f");

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
    /// The canonical mainnet bridge the challenge watches.
    pub bridge: Address,
}

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "Hopping Into Place"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        let level = ctfs
            .ethereum
            .paradigm_2023
            .hopping_into_place
            .ok_or_else(|| eyre::eyre!("level not yet deployed"))?;
        Ok(Target { address: level.address, bridge: level.bridge })
    }

    /// Mirror upstream's deploy script. Needs a mainnet fork: the bridge is a
    /// canonical mainnet contract. The player ends as the bridge's governance.
    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let deployer = &roles.deployer;
        let provider = roles.provider();

        println!("Deploying the Hopping Into Place challenge...");
        let bridge = IBridge::new(BRIDGE, provider.clone());
        let governance = bridge.governance().call().await?;

        deployer.transfer(governance, to_ether(1)).await?;
        bridge
            .sendToL2(
                U256::from(10),
                deployer.address(),
                to_ether(900),
                U256::ZERO,
                U256::ZERO,
                Address::ZERO,
                U256::ZERO,
            )
            .value(to_ether(900))
            .from(deployer.address())
            .send()
            .await?
            .watch()
            .await?;

        let contract = Challenge::deploy(provider, BRIDGE).await?;

        crate::anvil::impersonate(roles, governance).await?;
        crate::anvil::send_as(
            roles,
            governance,
            BRIDGE,
            bridge
                .setGovernance(roles.offender.address())
                .calldata()
                .to_owned(),
        )
        .await?;

        Ok(Target { address: *contract.address(), bridge: BRIDGE })
    }

    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        let provider = roles.provider();
        let contract = Challenge::new(self.address, provider.clone());

        let solved = contract.isSolved().call().await?;
        Ok(solved)
    }
}
