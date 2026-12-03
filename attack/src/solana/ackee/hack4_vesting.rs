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

use ctf::solana::ackee::level_4::*;
use solana_sdk::instruction::{AccountMeta, Instruction};
use solana_sdk::pubkey::Pubkey;

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Persistent setup context: the escrow is initialized on chain
    // (`target.escrow`, `target.escrow_token`, `target.mint`) with the
    // offender as the vesting recipient. When you have extracted the
    // secret, save it as plain text in .solana/answers/ackee-level-4.txt
    // — the runner submits it to the program.

    // Building blocks for raw instruction dispatch against the program:
    // the target carries the program id, the escrow PDA, its token
    // account, the mint and the funded sender.
    let _ = (
        target.program_id,
        target.escrow,
        target.escrow_token,
        target.mint,
        [AccountMeta::new(target.escrow, false)],
        Instruction::new_with_bytes(target.program_id, &[], vec![]),
        Pubkey::find_program_address(&[], &target.program_id),
    );

    // TODO: exploit the level
    let _ = offender;
    Ok(())
}
