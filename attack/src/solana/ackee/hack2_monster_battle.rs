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

use ctf::solana::ackee::level_2::*;
use solana_sdk::instruction::{AccountMeta, Instruction};
use solana_sdk::pubkey::Pubkey;

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Persistent setup context: `target.user1` / `target.user2` are the
    // funded explorer identities (keypairs), and `target.explorer1` /
    // `target.explorer2` their PDAs. Discovering the secret values
    // `init_explorer` accepts is part of this exploit.

    // Building blocks for raw instruction dispatch against the program:
    // the target carries the program id and both explorer PDAs, PDA
    // seeds derive with Pubkey::find_program_address, and Anchor
    // instruction selectors are sha256("global:<name>")[..8] passed as
    // the first 8 instruction bytes.
    let _ = (
        target.program_id,
        target.explorer1,
        target.explorer2,
        [AccountMeta::new(target.explorer1, false)],
        Instruction::new_with_bytes(target.program_id, &[], vec![]),
        Pubkey::find_program_address(&[], &target.program_id),
    );

    // TODO: exploit the level
    let _ = offender;
    Ok(())
}
