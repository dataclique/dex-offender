//! Paradigm CTF 2023 — Black Sheep.
//!
//! Drain funds from the simple bank.

use crate::{Level, Roles, to_ether};
use alloy::{primitives::Address, sol};
use async_trait::async_trait;

sol!(
    #[sol(rpc)]
    Challenge,
    "../lib/paradigm-ctf-2023/black-sheep/challenge/project/out/Challenge.sol/Challenge.json"
);

/// Initcode of upstream's `SimpleBank.huff`, compiled once with `huffc` and
/// recorded because the flake ships no Huff compiler and upstream compiles it
/// at deploy time through foundry-huff. Regenerate with
/// `nu scripts/compile-simple-bank.nu` after bumping the submodule.
const SIMPLE_BANK_INITCODE: &str =
    include_str!("../../../artifacts/paradigm_2023/simple_bank_initcode.hex");

/// Deploy the recorded initcode and return the new contract's address.
async fn deploy_simple_bank(roles: &Roles) -> eyre::Result<Address> {
    use alloy::{
        network::{ReceiptResponse, TransactionBuilder},
        providers::Provider as _,
    };

    let initcode = alloy::hex::decode(SIMPLE_BANK_INITCODE.trim())?;
    let receipt = roles
        .provider()
        .send_transaction(
            alloy::rpc::types::TransactionRequest::default()
                .create()
                .with_from(roles.deployer.address())
                .with_input(initcode),
        )
        .await?
        .get_receipt()
        .await?;
    receipt
        .contract_address()
        .ok_or_else(|| eyre::eyre!("simple bank deploy produced no address"))
}

#[cfg(test)]
mod tests {
    use super::SIMPLE_BANK_INITCODE;

    /// The recorded initcode must be the compiler's `PUSH <runtime length>
    /// DUP1 PUSH1 <prefix length> RETURNDATASIZE CODECOPY RETURNDATASIZE
    /// RETURN` prologue followed by exactly that many runtime bytes.
    #[test]
    fn recorded_initcode_declares_its_runtime_length() {
        let code = alloy::hex::decode(SIMPLE_BANK_INITCODE.trim()).unwrap();
        let (opcode, width) = match code[0] {
            0x60 => (0x60, 1),
            0x61 => (0x61, 2),
            other => {
                panic!("initcode must start with PUSH1/PUSH2, got {other:#x}")
            }
        };
        let declared = code[1..1 + width]
            .iter()
            .fold(0usize, |acc, byte| (acc << 8) | *byte as usize);
        // opcode, length immediate, DUP1, PUSH1 <prefix>, then four single-byte
        // opcodes.
        let prefix = 8 + width;
        let prologue = [
            &[opcode],
            &code[1..1 + width],
            &[0x80, 0x60, prefix as u8, 0x3d, 0x39, 0x3d, 0xf3],
        ]
        .concat();
        assert_eq!(code, [&prologue, &code[prefix..]].concat());
        assert_eq!(declared, code.len() - prefix);
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub address: Address,
    /// The Huff bank the challenge watches, holding the level's funds.
    pub bank: Address,
}

#[async_trait]
impl Level for Target {
    fn name(&self) -> &'static str {
        "Black Sheep"
    }

    fn from_file() -> eyre::Result<Self> {
        let ctfs = crate::CTFs::from_file()?;
        let level = ctfs
            .ethereum
            .paradigm_2023
            .black_sheep
            .ok_or_else(|| eyre::eyre!("level not yet deployed"))?;
        Ok(Target { address: level.address, bank: level.bank })
    }

    /// Mirror upstream's deploy script: deploy the Huff bank, fund it with
    /// 10 ether, then deploy `Challenge(bank)`.
    async fn set_up(roles: &Roles) -> eyre::Result<Self> {
        let provider = roles.provider();

        println!("Deploying the Black Sheep challenge...");
        let bank = deploy_simple_bank(roles).await?;
        roles.deployer.transfer(bank, to_ether(10)).await?;
        let contract = Challenge::deploy(provider, bank).await?;

        Ok(Target { address: *contract.address(), bank })
    }

    async fn check(&self, roles: &Roles) -> eyre::Result<bool> {
        let provider = roles.provider();
        let contract = Challenge::new(self.address, provider.clone());

        let solved = contract.isSolved().call().await?;
        Ok(solved)
    }
}
