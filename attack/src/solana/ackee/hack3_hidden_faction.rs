//! Ackee 3 — Hidden Faction.
//!
//! Goal: Reveal and submit the faction secret.
//!
//! The upstream `src-fragment` is partial disclosure: read it for the
//! accounts and rules only.
//!
//! Level sources (pinned checkout in this repo):
//! lib/solana-auditors-bootcamp/Capture-the-Flag/level-3

use ctf::solana::ackee::{AnswerLevel as _, level_2, level_3::Target};
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    message::Message,
    pubkey::Pubkey,
    signature::Signer as _,
    transaction::Transaction,
};

pub struct Exploit;

pub async fn attack(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Once you have the answer: submit_answer!(secret)?;
    let _ = (target, offender);
    Ok(())
}

const TOKEN_2022: &str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";
const ATA_PROGRAM: &str = "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL";

fn discriminator(name: &str) -> [u8; 8] {
    solana_sdk::hash::hash(format!("global:{name}").as_bytes()).to_bytes()[..8]
        .try_into()
        .expect("eight bytes")
}

/// Clanker verification: join the faction and submit the secret the
/// previous level revealed; the level's own check submits it again.
pub async fn attack_with_previous_answer(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    let rpc = offender.rpc_client();
    let member = offender.keypair.as_ref();
    let authority = target.faction_authority.as_ref();
    let ata_program: Pubkey = ATA_PROGRAM.parse()?;
    let token_program: Pubkey = TOKEN_2022.parse()?;
    let ata = Pubkey::find_program_address(
        &[
            member.pubkey().as_ref(),
            token_program.as_ref(),
            target.mint.as_ref(),
        ],
        &ata_program,
    )
    .0;

    let obtain = Instruction::new_with_bytes(
        target.program_id,
        &discriminator("obtain_faction_token"),
        vec![
            AccountMeta::new(authority.pubkey(), true),
            AccountMeta::new(target.faction, false),
            AccountMeta::new(target.mint, false),
            AccountMeta::new(member.pubkey(), true),
            AccountMeta::new(ata, false),
            AccountMeta::new_readonly(Pubkey::new_from_array([0u8; 32]), false),
            AccountMeta::new_readonly(token_program, false),
            AccountMeta::new_readonly(ata_program, false),
        ],
    );
    let message = Message::new(&[obtain], Some(&member.pubkey()));
    let tx = Transaction::new(
        &[member, authority],
        message,
        rpc.get_latest_blockhash().await?,
    );
    rpc.send_and_confirm_transaction(&tx).await?;

    let secret = level_2::Target::typed_player_answer()?.ok_or_else(|| {
        eyre::eyre!("the previous level's secret is not on file")
    })?;
    Target::submit_answer(secret)?;
    Ok(())
}
