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

pub mod ackee;
pub mod paradigm2022;

#[cfg(test)]
mod practice {
    use ctf::solana::ackee::{AnswerLevel as _, Check, level_1};
    use ctf::solana::{SolActor, rpc};

    use crate::solana::ackee::hack1_ancient_vault;

    #[tokio::test]
    #[ignore = "requires the deployed local Surfpool described in docs/solana.md"]
    async fn solana_progression() -> eyre::Result<()> {
        let offender =
            SolActor::from_file(&rpc::rpc_url()?, rpc::keypair_path())?;
        let target = level_1::Target::from_rpc(offender.rpc_client()).await?;
        let check = || async {
            let answer = level_1::Target::typed_player_answer()?;
            target.check_answer(offender.rpc_client(), answer.as_ref()).await
        };
        if !matches!(check().await?, Check::Complete) {
            hack1_ancient_vault::attack(&target, &offender).await?;
        }
        eyre::ensure!(
            matches!(check().await?, Check::Complete),
            "Ancient Vault is not solved"
        );
        Ok(())
    }
}
