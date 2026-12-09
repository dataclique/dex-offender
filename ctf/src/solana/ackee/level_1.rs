//! Ackee Bootcamp CTF — Level 1: Ancient Vault.
//!
//! Access the ancient vault by calling the `access_vault` instruction.

use crate::solana::{SolChain, SolRoles};
use solana_rpc_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;

use super::answers::{Check, Pending};
use solana_sdk::hash::hashv;

pub const PROGRAM_ID: &str = "7u6UPvrh9stwx6ApoYPyvn62ScvQtUc3fJgMQXKvbViK";

/// Public commitment from the next level's verification predicate: level 2
/// accepts this pair of secrets in `init_explorer`.
const LEVEL_TWO_COMMITMENT: &str =
    "497HQPU19duDXfWTFvXb2PZNCgnMcGRqLxuLXjWNkkii";

#[derive(Debug, Clone)]
pub struct Target {
    pub program_id: Pubkey,
}

pub use ackee_level_1_cpi::*;

/// Whether the submitted pair matches the commitment in either order. The
/// chain hashes the two secrets in a fixed order that nothing tells the
/// player, so the harness accepts both.
fn matches_in_either_order(pair: &[String; 2], commitment: &str) -> bool {
    let ordered = hashv(&[pair[0].as_bytes(), pair[1].as_bytes()]);
    let reversed = hashv(&[pair[1].as_bytes(), pair[0].as_bytes()]);
    [ordered, reversed].iter().any(|hash| hash.to_string() == commitment)
}

impl Target {
    /// Load the deployed first level without redeploying or resetting accounts.
    pub async fn from_rpc(rpc: &RpcClient) -> eyre::Result<Self> {
        let program_id = PROGRAM_ID.parse::<Pubkey>()?;
        let account = rpc
            .get_account_with_commitment(&program_id, rpc.commitment())
            .await?
            .value;
        eyre::ensure!(
            account.is_some_and(|account| account.executable),
            "Ancient Vault is not deployed; run cargo run -p ctf --bin deploy_levels -- solana"
        );
        Ok(Self { program_id })
    }

    pub async fn check_rpc(&self, rpc: &RpcClient) -> eyre::Result<bool> {
        let account = rpc
            .get_account_with_commitment(&self.vault_pda(), rpc.commitment())
            .await?
            .value;
        Ok(account.is_some_and(|account| account.owner == self.program_id))
    }

    /// Check the submitted pair of answers and the current chain objective.
    ///
    /// The pair is verified against the public commitment that level 2's
    /// `init_explorer` applies to the same two secrets, so no plaintext of
    /// the answers lives in this repository.
    pub async fn check_answer(
        &self,
        rpc: &RpcClient,
        answer: Option<&[String; 2]>,
    ) -> eyre::Result<Check> {
        match answer {
            None => Ok(Check::Pending(Pending::NoSubmission)),
            Some(answer)
                if !matches_in_either_order(answer, LEVEL_TWO_COMMITMENT) =>
            {
                Ok(Check::Pending(Pending::Rejected))
            }
            Some(_) => self.objective(rpc).await,
        }
    }

    /// The chain objective once the answer is accepted: the vault account
    /// exists and is owned by the level program.
    async fn objective(&self, rpc: &RpcClient) -> eyre::Result<Check> {
        Ok(if self.check_rpc(rpc).await? {
            Check::Complete
        } else {
            Check::Pending(Pending::Objective)
        })
    }

    pub fn set_up(
        chain: &Arc<dyn SolChain>,
        _roles: &SolRoles,
    ) -> eyre::Result<Self> {
        let program_id = PROGRAM_ID.parse::<Pubkey>()?;
        // Workspace-root-relative, resolved at compile time so the level
        // works regardless of the test binary's working directory.
        let so = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../lib/solana-auditors-bootcamp/Capture-the-Flag/level-1/target/deploy/level_1.so"
        );
        chain.deploy_program_from_file(program_id, so)?;
        Ok(Self { program_id })
    }

    /// PDA for the AncientVault account.
    pub fn vault_pda(&self) -> Pubkey {
        Pubkey::find_program_address(&[b"ancient_vault"], &self.program_id).0
    }

    pub fn check(&self, chain: &Arc<dyn SolChain>) -> bool {
        // Check that the vault account has been accessed (state changed)
        let vault = self.vault_pda();
        chain.get_account(&vault).is_some()
    }
}

#[cfg(test)]
mod answer_tests {
    use super::{Check, PROGRAM_ID, Pending, Target};
    use solana_rpc_client::nonblocking::rpc_client::{Mocks, RpcClient};
    use solana_rpc_client_api::request::RpcRequest;

    fn client_with_vault_owned_by(owner: Option<&str>) -> RpcClient {
        let mut mocks = Mocks::new();
        mocks.insert(
            RpcRequest::GetAccountInfo,
            serde_json::json!({
                "context": {"slot": 1},
                "value": owner.map(|owner| serde_json::json!({
                    "owner": owner,
                    "lamports": 1,
                    "data": ["", "base64"],
                    "executable": false,
                    "rentEpoch": 0
                }))
            }),
        );
        RpcClient::new_mock_with_mocks("succeeds".to_owned(), mocks)
    }

    #[tokio::test]
    async fn tells_a_missing_answer_from_a_rejected_one() -> eyre::Result<()> {
        let target = Target { program_id: PROGRAM_ID.parse()? };
        let rpc =
            client_with_vault_owned_by(Some(&target.program_id.to_string()));
        assert_eq!(
            target.check_answer(&rpc, None).await?,
            Check::Pending(Pending::NoSubmission)
        );
        assert_eq!(
            target
                .check_answer(&rpc, Some(&["wrong".into(), "pair".into()]))
                .await?,
            Check::Pending(Pending::Rejected)
        );
        Ok(())
    }

    #[tokio::test]
    async fn an_accepted_answer_needs_the_vault_on_chain() -> eyre::Result<()> {
        let target = Target { program_id: PROGRAM_ID.parse()? };
        let absent = client_with_vault_owned_by(None);
        let present =
            client_with_vault_owned_by(Some(&target.program_id.to_string()));
        assert_eq!(
            target.objective(&absent).await?,
            Check::Pending(Pending::Objective)
        );
        assert_eq!(target.objective(&present).await?, Check::Complete);
        Ok(())
    }

    #[test]
    fn a_pair_matches_the_commitment_in_either_order() {
        use super::matches_in_either_order;
        use solana_sdk::hash::hashv;

        let first = "first synthetic half";
        let second = "second synthetic half";
        let commitment =
            hashv(&[first.as_bytes(), second.as_bytes()]).to_string();
        let pair = |a: &str, b: &str| [a.to_owned(), b.to_owned()];
        assert!(matches_in_either_order(&pair(first, second), &commitment));
        assert!(matches_in_either_order(&pair(second, first), &commitment));
        assert!(!matches_in_either_order(&pair(first, "other"), &commitment));
    }
}
