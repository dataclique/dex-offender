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

use anchor_client::{Client, Cluster};
use ctf::solana::ackee::level_5::*;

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
    //
    // Typed program handle — the level module re-exports the generated
    // bindings (accounts::, instruction::, state::) for every
    // instruction in the IDL:
    //
    //   let client = Client::new(Cluster::Localnet, offender.keypair.clone());
    //   let program = client.program(target.program_id)?;
    //   program
    //       .request()
    //       .accounts(accounts::Withdraw { ... })
    //       .args(instruction::Withdraw { ... })
    //       .signer(escrow_token_keypair)
    //       .send()
    //       .await?;
    let client = Client::new(Cluster::Localnet, offender.keypair.clone());
    let program = client.program(target.program_id)?;

    // TODO: exploit the level
    let _ = program;
    Ok(())
}
