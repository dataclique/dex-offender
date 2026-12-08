//! Ackee 2 — Monster Battle.
//!
//! Goal: Get `reveal_secret` to succeed for BOTH explorers — each needs
//! enough experience and monsters defeated, and the two supplied
//! secrets must match. The explorers start uninitialized; discovering
//! secret values `init_explorer` accepts and initializing both
//! explorers is the exploit.
//!
//! The upstream `src-fragment` is partial disclosure, NOT the compiled
//! source: it declares a different program id than the deployed one and
//! stubs `reveal_secret` ("Nothing to see here") with no checks. The
//! deployed `.so` and the IDL are the ground truth; read the fragment
//! for the game rules and state layout only.
//!
//! Level sources (pinned checkout in this repo):
//! lib/solana-auditors-bootcamp/Capture-the-Flag/level-2
//! Upstream (commit bc0d25c; HINTS/ spoilers sit one directory up):
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25c/Capture-the-Flag/level-2

use ctf::solana::ackee::level_2::Target;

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
