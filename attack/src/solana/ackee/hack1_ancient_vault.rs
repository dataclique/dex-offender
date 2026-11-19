//! Ackee Bootcamp 1 — Ancient Vault.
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

use anchor_client::{
    Client, Cluster, anchor_lang::solana_program::system_program,
};
use ctf::solana::ackee::level_1::*;

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Once you have the answer: submit_answer![first, second]?;
    // Starter context from the upstream exploit harness:
    // offender is the funded fresh keypair; the vault PDA is
    let ancient_vault = target.vault_pda();

    // Typed program handle — the sol! equivalent for Anchor programs.
    // Level 1's types (instruction args, account structs) are re-exported
    // from this level module via the CPI crate.
    let client = Client::new(Cluster::Localnet, offender.keypair.clone());
    let program = client.program(target.program_id)?;

    program
        .request()
        .accounts(accounts::AccessVault {
            system_program: system_program::ID,
            explorer: offender.pubkey(),
            ancient_vault,
        })
        .args(instruction::AccessVault { _pin: 0 })
        .send()
        .await?;

    Ok(())
}