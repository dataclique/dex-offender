//! Ackee 4 — Vesting.
//!
//! Goal: Withdraw early from the initialized vesting escrow so
//! `reveal_secret(secret)` succeeds for the holder. Setup initializes
//! the escrow on the persistent chain; if the runtime's Token-2022
//! rejects the pinned program's CPI encoding, deployment reports the
//! exact failure and the runner marks this level blocked.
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
    // When you have extracted the secret, save it as plain text in
    // .solana/answers/ackee-level-4.txt — the runner submits it to the
    // program.
    // TODO: exploit the level
    let _ = (target, offender);
    Ok(())
}
