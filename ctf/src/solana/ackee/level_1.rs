//! Ackee Bootcamp CTF — Level 1: Ancient Vault.
//!
//! Access the ancient vault by calling the `access_vault` instruction.

use crate::solana::{SolChain, SolRoles};
use solana_rpc_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;

use super::answers::{Check, Pending, rejection};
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

    /// Whether the AncientVault account exists and belongs to the level
    /// program. The runner uses this only to recognise an earlier
    /// `access_vault` attempt; it plays no part in completion.
    pub async fn check_rpc(&self, rpc: &RpcClient) -> eyre::Result<bool> {
        let account = rpc
            .get_account_with_commitment(&self.vault_pda(), rpc.commitment())
            .await?
            .value;
        Ok(account.is_some_and(|account| account.owner == self.program_id))
    }

    /// Check the submitted pair of answers.
    ///
    /// The pair is verified against the public commitment that level 2's
    /// `init_explorer` applies to the same two secrets, so no plaintext of
    /// the answers lives in this repository. The commitment is the whole
    /// predicate: the vault account on chain is the intended route to the
    /// secrets, not the level's completion, because a wrong `access_vault`
    /// pin cannot be retried and must not brick a holder of both secrets.
    pub fn check_answer(&self, answer: Option<&[String; 2]>) -> Check {
        self.check_answer_against(answer, LEVEL_TWO_COMMITMENT)
    }

    /// `check_answer` against an explicit commitment, so tests can exercise
    /// the accepted branch without a plaintext answer.
    fn check_answer_against(
        &self,
        answer: Option<&[String; 2]>,
        commitment: &str,
    ) -> Check {
        match answer {
            None => Check::Pending(Pending::NoSubmission),
            Some(answer) if !matches_in_either_order(answer, commitment) => {
                Check::Pending(Pending::Rejected(rejection(
                    &answer.concat(),
                    "the two answers, in either order, do not hash to the secrets' published commitment",
                )))
            }
            Some(_) => Check::Complete,
        }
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
    use super::{Check, PROGRAM_ID, Pending, Target, rejection};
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
    async fn tells_a_missing_answer_from_a_rejected_one() {
        let target = Target {
            program_id: PROGRAM_ID.parse().expect("program id parses"),
        };
        assert_eq!(
            target.check_answer(None),
            Check::Pending(Pending::NoSubmission)
        );
        assert_eq!(
            target.check_answer(Some(&["wrong".into(), "pair".into()])),
            Check::Pending(Pending::Rejected(rejection(
                &"wrongpair".to_owned(),
                "the two answers, in either order, do not hash to the secrets' published commitment",
            )))
        );
    }

    #[test]
    fn an_accepted_answer_completes_level_one_without_the_vault() {
        use solana_sdk::hash::hashv;

        let pair =
            ["first synthetic half".to_owned(), "second half".to_owned()];
        let commitment =
            hashv(&[pair[0].as_bytes(), pair[1].as_bytes()]).to_string();
        let target = Target {
            program_id: PROGRAM_ID.parse().expect("program id parses"),
        };

        assert_eq!(
            target.check_answer_against(None, &commitment),
            Check::Pending(Pending::NoSubmission)
        );
        assert_eq!(
            target.check_answer_against(
                Some(&["wrong".into(), "pair".into()]),
                &commitment
            ),
            Check::Pending(Pending::Rejected(rejection(
                &"wrongpair".to_owned(),
                "the two answers, in either order, do not hash to the secrets' published commitment",
            )))
        );
        assert_eq!(
            target.check_answer_against(Some(&pair), &commitment),
            Check::Complete,
            "a pair matching the commitment completes the level with no vault on chain"
        );
        assert_eq!(
            target.check_answer_against(
                Some(&[pair[1].clone(), pair[0].clone()]),
                &commitment
            ),
            Check::Complete,
            "the order of the two secrets does not matter"
        );
    }

    #[tokio::test]
    async fn the_vault_objective_is_reported_separately() -> eyre::Result<()> {
        let target = Target {
            program_id: PROGRAM_ID.parse().expect("program id parses"),
        };
        assert!(!target.check_rpc(&client_with_vault_owned_by(None)).await?);
        assert!(
            target
                .check_rpc(&client_with_vault_owned_by(Some(
                    &target.program_id.to_string()
                )))
                .await?
        );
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
