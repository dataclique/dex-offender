//! Solana solution scaffolds, one directory per wargame (mirroring the
//! EVM layout under `attack/src/ethereum/`).
//!
//! All five Ackee levels are enabled in the runner. Start Surfpool and
//! deploy all levels as described in the repository README.
//! Attack callbacks receive only the offender's `SolActor`, which implements
//! Solana's native `Signer` trait and exposes `rpc_client() -> &RpcClient`.
//! Build transactions with the Solana SDK and use that client directly.
//! Setup identities that the levels require you to co-sign with (level
//! 2's two explorer users, level 3's faction authority) are exposed by
//! the level's `Target`.
//!
//! ## Role boundary
//!
//! Attack callbacks cannot receive setup roles.
//!
//! ```compile_fail
//! async fn cannot_pass_setup_roles(
//!     target: &ctf::solana::ackee::level_1::Target,
//!     roles: &ctf::solana::SolRoles,
//! ) -> eyre::Result<()> {
//!     attack::solana::ackee::hack1_ancient_vault::attack(target, roles).await
//! }
//! ```
//!
//! ```compile_fail
//! async fn cannot_pass_setup_roles(
//!     target: &ctf::solana::ackee::level_2::Target,
//!     roles: &ctf::solana::SolRoles,
//! ) -> eyre::Result<()> {
//!     attack::solana::ackee::hack2_monster_battle::attack(target, roles).await
//! }
//! ```
//!
//! ```compile_fail
//! async fn cannot_pass_setup_roles(
//!     target: &ctf::solana::ackee::level_3::Target,
//!     roles: &ctf::solana::SolRoles,
//! ) -> eyre::Result<()> {
//!     attack::solana::ackee::hack3_hidden_faction::attack(target, roles).await
//! }
//! ```
//!
//! ```compile_fail
//! async fn cannot_pass_setup_roles(
//!     target: &ctf::solana::ackee::level_4::Target,
//!     roles: &ctf::solana::SolRoles,
//! ) -> eyre::Result<()> {
//!     attack::solana::ackee::hack4_vesting::attack(target, roles).await
//! }
//! ```
//!
//! ```compile_fail
//! async fn cannot_pass_setup_roles(
//!     target: &ctf::solana::ackee::level_5::Target,
//!     roles: &ctf::solana::SolRoles,
//! ) -> eyre::Result<()> {
//!     attack::solana::ackee::hack5_guardian_escrow::attack(target, roles).await
//! }
//! ```
//!
//! ```compile_fail
//! async fn cannot_pass_setup_roles(
//!     target: &ctf::solana::hana::Target,
//!     roles: &ctf::solana::SolRoles,
//! ) -> eyre::Result<()> {
//!     attack::solana::paradigm2022::hack_hana::attack(target, roles).await
//! }
//! ```
//!

use std::io::Write;
use std::path::{Path, PathBuf};

use eyre::{WrapErr, ensure};

pub mod ackee;
pub mod paradigm2022;

fn player_answer(level: u8) -> Option<String> {
    player_answer_in(&answers_dir(), level)
}

fn submit_answer(level: u8, answer: impl AsRef<str>) -> eyre::Result<()> {
    submit_answer_in(&answers_dir(), level, answer.as_ref())
}

fn answers_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../.solana/answers")
}

fn answer_path(dir: &Path, level: u8) -> PathBuf {
    dir.join(format!("ackee-level-{level}.txt"))
}

fn player_answer_in(dir: &Path, level: u8) -> Option<String> {
    std::fs::read_to_string(answer_path(dir, level))
        .ok()
        .map(|text| text.trim_end_matches(['\r', '\n']).to_string())
        .filter(|answer| !answer.is_empty())
}

fn submit_answer_in(dir: &Path, level: u8, answer: &str) -> eyre::Result<()> {
    ensure!(
        matches!(level, 1..=5),
        "Ackee level {level} does not accept answers"
    );
    let answer = answer.trim_end_matches(['\r', '\n']);
    ensure!(!answer.is_empty(), "Ackee level {level} answer is empty");

    std::fs::create_dir_all(dir).wrap_err("create Ackee answer directory")?;
    let mut file = tempfile::NamedTempFile::new_in(dir)
        .wrap_err("create temporary Ackee answer file")?;
    file.write_all(answer.as_bytes()).wrap_err("write Ackee answer")?;
    file.persist(answer_path(dir, level))
        .map_err(|error| error.error)
        .wrap_err("save Ackee answer")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{player_answer_in, submit_answer_in};

    #[test]
    fn submitted_answer_is_available_for_the_same_level() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("answers");
        assert_eq!(player_answer_in(&dir, 3), None);

        submit_answer_in(&dir, 3, " synthetic answer €\r\n")?;
        assert_eq!(
            player_answer_in(&dir, 3).as_deref(),
            Some(" synthetic answer €"),
            "a submitted answer must be readable by the runner"
        );
        assert_eq!(player_answer_in(&dir, 4), None);

        submit_answer_in(&dir, 3, "replacement")?;
        assert_eq!(player_answer_in(&dir, 3).as_deref(), Some("replacement"));
        Ok(())
    }

    #[test]
    fn level_one_submission_persists_both_parts() -> eyre::Result<()> {
        use super::ackee::AnswerPayload as _;

        let temp = tempfile::tempdir()?;
        let answer =
            ["first synthetic part".to_owned(), "line two\n".to_owned()];
        submit_answer_in(temp.path(), 1, &answer.clone().encode()?)?;
        let saved =
            player_answer_in(temp.path(), 1).expect("saved level one answer");
        assert_eq!(<[String; 2]>::decode(saved)?, answer);
        Ok(())
    }

    #[test]
    fn every_ackee_level_accepts_submissions() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        for level in 1..=5 {
            submit_answer_in(temp.path(), level, "synthetic answer")?;
        }
        Ok(())
    }

    #[test]
    fn empty_submission_preserves_the_previous_answer() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path();
        submit_answer_in(dir, 4, "previous")?;

        assert!(submit_answer_in(dir, 4, "\r\n").is_err());
        assert_eq!(player_answer_in(dir, 4).as_deref(), Some("previous"));
        Ok(())
    }

    #[test]
    fn a_level_without_answer_submission_is_rejected() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("answers");

        assert!(submit_answer_in(&dir, 6, "synthetic answer").is_err());
        assert!(!dir.exists());
        Ok(())
    }

    #[test]
    fn a_failed_write_is_reported() -> eyre::Result<()> {
        let file = tempfile::NamedTempFile::new()?;
        let error = submit_answer_in(file.path(), 5, "synthetic answer")
            .expect_err("an answer directory cannot be a regular file");
        assert!(error.to_string().contains("create Ackee answer directory"));
        Ok(())
    }
}

#[cfg(test)]
mod practice {
    use crate::solana::ackee::{
        AnswerLevel as _, check_ancient_vault_answer, hack1_ancient_vault,
    };
    use ctf::solana::{SolActor, ackee::level_1, rpc};

    #[tokio::test]
    #[ignore = "requires the deployed local Surfpool described in README.md"]
    async fn solana_progression() -> eyre::Result<()> {
        let offender =
            SolActor::from_file(&rpc::rpc_url()?, rpc::keypair_path())?;
        let target = level_1::Target::from_rpc(offender.rpc_client()).await?;
        let check = || async {
            let answer = level_1::Target::typed_player_answer()?;
            check_ancient_vault_answer(
                &target,
                offender.rpc_client(),
                answer.as_ref(),
            )
            .await
        };
        if !check().await? {
            hack1_ancient_vault::attack(&target, &offender).await?;
        }
        eyre::ensure!(check().await?, "Ancient Vault is not solved");
        Ok(())
    }
}
