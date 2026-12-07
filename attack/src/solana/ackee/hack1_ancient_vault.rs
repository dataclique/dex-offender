//! Ackee 1 — Ancient Vault.
//!
//! Goal: Make the program create its `ancient_vault` account — the vault
//! PDA (seed `ancient_vault`) existing on chain is the solved state.
//!
//! This level ships prebuilt only upstream: there is no readable program
//! source. Its interface (instructions, accounts, seeds) is defined by
//! the IDL, and the vault is yours to probe once it exists.
//!
//! Upstream starter (`tests/exploit.ts`): a freshly funded keypair —
//! that is the offender identity here — and the vault PDA derivation.
//!
//! Level sources (pinned checkout in this repo):
//! lib/solana-auditors-bootcamp/Capture-the-Flag/level-1
//! Upstream (commit bc0d25c; HINTS/ spoilers sit one directory up):
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25c/Capture-the-Flag/level-1

use ctf::solana::ackee::level_1::Target;

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Once you have the answer: submit_answer!([first, second])?;
    // TODO: exploit the level
    let _ = (target, offender);
    Ok(())
}
