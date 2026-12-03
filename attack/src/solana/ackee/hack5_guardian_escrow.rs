//! Ackee 5 — Guardian Escrow.
//!
//! Goal: Obtain the secret from the guardian-protected escrow the
//! setup initializes (classic SPL Token; the verification program is
//! deployed at its canonical address alongside the level program).
//!
//! Level sources (pinned checkout in this repo):
//! lib/solana-auditors-bootcamp/Capture-the-Flag/level-5
//! Upstream (commit bc0d25c; HINTS/ spoilers sit one directory up):
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25c/Capture-the-Flag/level-5

use ctf::solana::ackee::level_5::*;

// Standard building blocks for the attack: raw instruction dispatch
// (AccountMeta + Instruction), PDA derivation (Pubkey), and the Anchor
// selector convention sha256("global:<name>")[..8] as the first 8
// instruction bytes. The allow keeps the scaffold quiet until the
// attack code uses them.
#[allow(unused_imports)]
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
};

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Persistent setup context: the guardian escrow is initialized on
    // chain (`target.escrow`, `target.escrow_token`, `target.mint`)
    // with the offender as the recipient. When you have extracted the
    // secret, save it as plain text in .solana/answers/ackee-level-5.txt
    // — the runner submits it to the program.

    // TODO: exploit the level
    let _ = target;
    let _ = offender;
    Ok(())
}
