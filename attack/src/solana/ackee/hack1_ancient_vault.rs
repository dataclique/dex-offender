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
//! Level directory (IDL, tests, HINTS/ — progressive spoilers):
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25c/Capture-the-Flag/level-1

use ctf::solana::ackee::level_1::*;

use anchor_client::{
    Client, Cluster, anchor_lang::solana_program::system_program,
};
use solana_transaction_status_client_types::UiTransactionEncoding;

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Once you have the answer: submit_answer!([first, second])?;
    // Starter context from the upstream exploit harness:
    // offender is the funded fresh keypair; the vault PDA is
    let ancient_vault = target.vault_pda();

    // Typed program handle — the sol! equivalent for Anchor programs.
    // Level 1's types (instruction args, account structs) are re-exported
    // from this level module via the CPI crate.
    let client = Client::new(Cluster::Localnet, offender.keypair.clone());
    println!("Target program ID: {}", target.program_id);
    let program = client.program(target.program_id)?;

    let rpc = offender.rpc_client();

    let sig = program
        .request()
        .accounts(accounts::AccessVault {
            system_program: system_program::ID,
            explorer: offender.pubkey(),
            ancient_vault,
        })
        .args(instruction::AccessVault { _pin: 0x8 })
        .send()
        .await?;

    let tx = rpc.get_transaction(&sig, UiTransactionEncoding::Base64).await?;
    let logs = tx
        .transaction
        .meta
        .and_then(|meta| meta.log_messages.map_or_else(|| None, Some));

    for line in logs.unwrap_or_default() {
        println!("{line}");
    }

    let account: state::AncientVault =
        program.account(target.vault_pda()).await?;
    println!("secret2: {}", account.secret2);

    let secret1 =
        "f12204deadbe4fb5bbf232ddaed88052d91739ef21245437dc41de016e06c7f5";

    // let secret2 =
    //     "81e538870547130f1418f79a6a8bd378e1e21c5ad6d5e27ef6e6c478fac44714";

    submit_answer!([secret1, &account.secret2])?;

    Ok(())
}
