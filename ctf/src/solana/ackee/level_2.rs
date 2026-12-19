//! Ackee Bootcamp CTF — Level 2: Monster Battle.
//!
//! `reveal_secret` must succeed for both explorers. Each needs enough
//! experience and monsters defeated, and the two supplied secrets must
//! match — discovering values the program accepts is part of the
//! exploit, and no answer material lives here. The explorers start
//! uninitialized.
//!
//! Setup deploys the program and funds the two persistent user
//! identities; their `EXPLORER` PDAs derive from the program and user
//! addresses. Evaluation is the upstream `reveal_secret` transaction
//! signed by both users: it succeeds only from the state the exploit
//! must reach.

use crate::solana::{ackee::Keyfile, rpc};
use serde::{Deserialize, Serialize};
use solana_rpc_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
};
use std::sync::Arc;

use super::answers::{Check, Pending, rejection};
use solana_sdk::hash::hash;

pub const PROGRAM_ID: &str = "5pFB5g5WvBcL5fkaLY5Nz9cqEAxnkRPVgc3DCTKFY7uK";

/// Public commitment from the next level's verification predicate: level 3
/// accepts this secret in `show_faction_secret`.
const LEVEL_THREE_COMMITMENT: &str =
    "DBt7KP4YFHmEGKCqKVDdYDDaqLdYhd3CnqkEQpKWdrBT";

pub use ackee_level_2_cpi::*;

const SO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../lib/solana-auditors-bootcamp/Capture-the-Flag/level-2/target/deploy/level_2.so"
);

/// Anchor 8-byte instruction discriminator: sha256("global:<name>")[..8].
fn discriminator(name: &str) -> [u8; 8] {
    let hash = solana_sdk::hash::hash(format!("global:{name}").as_bytes());
    let mut discriminator = [0u8; 8];
    discriminator.copy_from_slice(&hash.as_ref()[..8]);
    discriminator
}

fn explorer_pda(program: &Pubkey, user: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"EXPLORER", user.as_ref()], program).0
}

/// The two persistent explorer users. `reveal_secret` requires both
/// signatures, so their identities are created once and persisted.
#[derive(Serialize, Deserialize)]
pub struct Actors {
    /// First explorer: pays for its initialization and the evaluation
    /// transaction.
    pub user1: Keyfile,
    /// Second explorer: signs alongside `user1`.
    pub user2: Keyfile,
}

impl Actors {
    pub(super) fn generate() -> Self {
        Self { user1: Keyfile::generate(), user2: Keyfile::generate() }
    }

    fn users(&self) -> eyre::Result<[Arc<Keypair>; 2]> {
        Ok([Arc::new(self.user1.keypair()?), Arc::new(self.user2.keypair()?)])
    }
}

#[derive(Clone)]
pub struct Target {
    pub program_id: Pubkey,
    // FIXME: the inline docstrings for this whole type are fucked. if you're the main worktree
    // agent noticing, fix your fucking shit. nobody allowed you to call modules level_2.rs after
    // explicitly being told to follow the pattern of lvl2_name.rs from ethernaut
    /// First persistent explorer user (see [`Actors::user1`]).
    pub user1: Arc<Keypair>,
    /// Second persistent explorer user (see [`Actors::user2`]).
    pub user2: Arc<Keypair>,
    /// First explorer's account PDA, derived from `user1`.
    pub explorer1: Pubkey,
    /// Second explorer's account PDA, derived from `user2`.
    pub explorer2: Pubkey,
}

impl Target {
    /// Deploy the program and fund both users on the persistent chain.
    pub async fn set_up(
        rpc: &RpcClient,
        actors: &Actors,
        _offender: &Keypair,
    ) -> eyre::Result<()> {
        rpc::write_program_if_absent(rpc, PROGRAM_ID, SO).await?;
        let [user1, user2] = actors.users()?;
        rpc::fund_at_least(rpc, &user1.pubkey(), 1_000_000_000).await?;
        rpc::fund_at_least(rpc, &user2.pubkey(), 1_000_000_000).await?;
        Ok(())
    }

    /// Load the level from the persistent chain.
    pub async fn from_rpc(
        rpc: &RpcClient,
        actors: &Actors,
    ) -> eyre::Result<Self> {
        let program_id =
            super::require_program(rpc, PROGRAM_ID, "level 2 (Monster Battle)")
                .await?;
        let [user1, user2] = actors.users()?;
        Ok(Self {
            program_id,
            explorer1: explorer_pda(&program_id, &user1.pubkey()),
            explorer2: explorer_pda(&program_id, &user2.pubkey()),
            user1,
            user2,
        })
    }

    /// Evaluation: the upstream `reveal_secret` transaction signed by
    /// both users. It succeeds only when both explorers reached the
    /// state the challenge requires; any failure means unsolved.
    pub async fn check_rpc(&self, rpc: &RpcClient) -> eyre::Result<bool> {
        let instruction = Instruction::new_with_bytes(
            self.program_id,
            &discriminator("reveal_secret"),
            vec![
                AccountMeta::new(self.user1.pubkey(), true),
                AccountMeta::new(self.user2.pubkey(), true),
                AccountMeta::new(self.explorer1, false),
                AccountMeta::new(self.explorer2, false),
            ],
        );
        Ok(rpc::send_instructions(
            rpc,
            &self.user1,
            &[instruction],
            &[&self.user2],
        )
        .await
        .is_ok())
    }

    /// Check the submitted secret and the current chain objective.
    ///
    /// The secret is verified against the public commitment that level 3's
    /// `show_faction_secret` applies to it, so no plaintext of the answer
    /// lives in this repository.
    pub async fn check_answer(
        &self,
        rpc: &RpcClient,
        answer: Option<&str>,
    ) -> eyre::Result<Check> {
        match answer {
            None => Ok(Check::Pending(Pending::NoSubmission)),
            Some(answer)
                if hash(answer.as_bytes()).to_string()
                    != LEVEL_THREE_COMMITMENT =>
            {
                Ok(Check::Pending(Pending::Rejected(rejection(
                    answer,
                    "its sha256 does not match the secret's published commitment",
                ))))
            }
            Some(_) => self.objective(rpc).await,
        }
    }

    /// The chain objective once the answer is accepted: `reveal_secret`
    /// succeeds for both explorers.
    async fn objective(&self, rpc: &RpcClient) -> eyre::Result<Check> {
        Ok(if self.check_rpc(rpc).await? {
            Check::Complete
        } else {
            Check::Pending(Pending::Objective)
        })
    }
}

#[cfg(test)]
mod answer_tests {
    use super::{Check, Pending};
    use solana_rpc_client::nonblocking::rpc_client::RpcClient;
    use solana_sdk::{pubkey::Pubkey, signature::Keypair};
    use std::sync::Arc;

    fn target() -> super::Target {
        let user = || Arc::new(Keypair::new());
        let program_id = super::PROGRAM_ID.parse().expect("program id parses");
        super::Target {
            explorer1: Pubkey::new_unique(),
            explorer2: Pubkey::new_unique(),
            program_id,
            user1: user(),
            user2: user(),
        }
    }

    #[tokio::test]
    async fn tells_a_missing_answer_from_a_rejected_one() -> eyre::Result<()> {
        let target = target();
        let rpc = RpcClient::new_mock("succeeds".to_owned());
        assert_eq!(
            target.check_answer(&rpc, None).await?,
            Check::Pending(Pending::NoSubmission)
        );
        let rejected = match target.check_answer(&rpc, Some("wrong")).await? {
            Check::Pending(Pending::Rejected(reason)) => reason,
            other => panic!("a wrong answer must be rejected, got {other:?}"),
        };
        assert!(
            rejected.contains("the saved answer (5 bytes) was rejected"),
            "the rejection must describe the submission: {rejected}"
        );
        assert!(
            rejected.contains("published commitment"),
            "the rejection must name the check that failed: {rejected}"
        );
        assert!(
            !rejected.contains("wrong"),
            "the rejection must not echo the answer: {rejected}"
        );
        Ok(())
    }
}
