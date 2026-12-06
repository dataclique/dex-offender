//! Ackee 3 — Hidden Faction.
//!
//! Goal: Make `show_faction_secret` succeed for a member who holds
//! exactly one faction token — join the faction, obtain the token, and
//! reveal the secret. The offender is the joining member; the faction
//! authority that co-signs joins is exposed by the target.
//!
//! The upstream `src-fragment` declares the same program id as the
//! deployed program (unlike level 2), so it reads as the real source.
//!
//! Level sources (pinned checkout in this repo):
//! lib/solana-auditors-bootcamp/Capture-the-Flag/level-3
//! Upstream (commit bc0d25c; HINTS/ spoilers sit one directory up):
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25c/Capture-the-Flag/level-3

use anchor_client::{Client, Cluster};
use ctf::solana::ackee::level_3::*;

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Persistent setup context: the faction and its mint are
    // initialized on chain (`target.faction`, `target.mint`);
    // `target.faction_authority` co-signs `obtain_faction_token`, and
    // the offender is the joining member. When you have extracted the
    // secret, save it as plain text in
    // .solana/answers/ackee-level-3.txt — the runner submits it to the
    // program.
    //
    // Typed program handle — the level module re-exports the generated
    // bindings (accounts::, instruction::, state::) for every
    // instruction in the IDL:
    //
    //   let client = Client::new(Cluster::Localnet, offender.keypair.clone());
    //   let program = client.program(target.program_id)?;
    //   program
    //       .request()
    //       .accounts(accounts::ObtainFactionToken { ... })
    //       .args(instruction::ObtainFactionToken { ... })
    //       .signer(target.faction_authority.as_ref())
    //       .send()
    //       .await?;
    let client = Client::new(Cluster::Localnet, offender.keypair.clone());
    let program = client.program(target.program_id)?;

    // TODO: exploit the level
    let _ = program;
    Ok(())
}
