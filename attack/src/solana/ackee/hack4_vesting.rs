//! Ackee 4 — Vesting.
//!
//! Goal: Reveal and submit the vesting secret.
//!
//! Level sources (pinned checkout in this repo):
//! lib/solana-auditors-bootcamp/Capture-the-Flag/level-4
//! Upstream (commit bc0d25c; HINTS/ spoilers sit one directory up):
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25c/Capture-the-Flag/level-4

use ctf::solana::ackee::level_4::Target;

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Once you have the answer: submit_answer!(secret)?;
    // TODO: exploit the level
    let _ = (target, offender);
    Ok(())
}
