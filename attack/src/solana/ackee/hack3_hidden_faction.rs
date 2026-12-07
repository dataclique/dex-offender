//! Ackee 3 — Hidden Faction.
//!
//! Goal: Reveal and submit the faction secret.
//!
//! Level sources (pinned checkout in this repo):
//! lib/solana-auditors-bootcamp/Capture-the-Flag/level-3
//! Upstream (commit bc0d25c; HINTS/ spoilers sit one directory up):
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25c/Capture-the-Flag/level-3

use ctf::solana::ackee::level_3::Target;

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
