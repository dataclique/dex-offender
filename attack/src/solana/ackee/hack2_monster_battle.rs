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

use anchor_client::{
    Client, Cluster, Signer, anchor_lang::solana_program::system_program,
};
use ctf::solana::ackee::level_2::*;

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    let level1_secret1 =
        "f12204deadbe4fb5bbf232ddaed88052d91739ef21245437dc41de016e06c7f5";

    let level1_secret2 =
        "81e538870547130f1418f79a6a8bd378e1e21c5ad6d5e27ef6e6c478fac44714";

    let secret = "497HQPU19duDXfWTFvXb2PZNCgnMcGRqLxuLXjWNkkiiac";
    submit_answer!(secret)?;

    let client1 = Client::new(Cluster::Localnet, target.user1.clone());
    let program1 = client1.program(target.program_id)?;

    let explorer1: Result<state::Explorer, _> =
        program1.account(target.explorer1).await;

    if let Err(_) = explorer1 {
        println!("Initializing explorer 1...");
        program1
            .request()
            .accounts(accounts::InitExplorer {
                system_program: system_program::ID,
                explorer_account: target.explorer1,
                user: target.user1.pubkey(),
            })
            .args(instruction::InitExplorer {
                _secret1: level1_secret1.to_string(),
                _secret2: level1_secret2.to_string(),
            })
            .send()
            .await?;
    }

    let explorer1: state::Explorer = program1.account(target.explorer1).await?;
    println!("{explorer1:?}");

    let client2 = Client::new(Cluster::Localnet, target.user2.clone());
    let program2 = client2.program(target.program_id)?;

    let explorer2: Result<state::Explorer, _> =
        program2.account(target.explorer2).await;

    if let Err(_) = explorer2 {
        println!("Initializing explorer 2...");
        program2
            .request()
            .accounts(accounts::InitExplorer {
                system_program: system_program::ID,
                explorer_account: target.explorer2,
                user: target.user2.pubkey(),
            })
            .args(instruction::InitExplorer {
                _secret1: level1_secret1.to_string(),
                _secret2: level1_secret2.to_string(),
            })
            .send()
            .await?;
    }

    let explorer2: state::Explorer = program2.account(target.explorer2).await?;
    println!("{explorer2:?}");

    Ok(())
}
