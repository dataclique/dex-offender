//! Ackee 2 — Monster Battle.
//!
//! Goal: Get `reveal_secret` to succeed for BOTH explorers — each needs
//! enough experience and monsters defeated, and the two supplied
//! secrets must match. The explorers start uninitialized; discovering
//! secret values `init_explorer` accepts and initializing both
//! explorers is the exploit.
//!
//! Sources (readable source fragment upstream):
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25cce79b482599a2dde37c3fb112e17e9d0d/Capture-the-Flag/level-2/src-fragment
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/blob/bc0d25cce79b482599a2dde37c3fb112e17e9d0d/Capture-the-Flag/level-2/target/idl/level_2.json
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/blob/bc0d25cce79b482599a2dde37c3fb112e17e9d0d/Capture-the-Flag/level-2/tests/exploit.ts
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25cce79b482599a2dde37c3fb112e17e9d0d/Capture-the-Flag/HINTS/level-2
//! (HINTS are the upstream's progressive spoilers — open only if you
//! want them.)

use anchor_client::{Client, Cluster};
use ctf::solana::ackee::level_2::*;

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Persistent setup context: `target.user1` / `target.user2` are the
    // funded explorer identities (keypairs), and `target.explorer1` /
    // `target.explorer2` their PDAs. Discovering the secret values
    // `init_explorer` accepts is part of this exploit.
    //
    // Typed program handle — the level module re-exports the generated
    // bindings (accounts::, instruction::, state::) for every
    // instruction in the IDL:
    //
    //   let client = Client::new(Cluster::Localnet, user.keypair.clone());
    //   let program = client.program(target.program_id)?;
    //   program
    //       .request()
    //       .accounts(accounts::InitExplorer { ... })
    //       .args(instruction::InitExplorer { ... })
    //       .send()
    //       .await?;
    let client = Client::new(Cluster::Localnet, offender.keypair.clone());
    let program = client.program(target.program_id)?;

    // TODO: exploit the level
    let _ = program;
    Ok(())
}
