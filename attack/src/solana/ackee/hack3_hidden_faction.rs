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
    Target::submit_answer(secret.clone())?;

    // Ask the program to show the faction secret and keep what it prints
    // for the next level.
    let member_ata = ata;
    let mut show_data = discriminator("show_faction_secret").to_vec();
    show_data.extend_from_slice(&(secret.len() as u32).to_le_bytes());
    show_data.extend_from_slice(secret.as_bytes());
    let show = Instruction::new_with_bytes(
        target.program_id,
        &show_data,
        vec![
            AccountMeta::new(member.pubkey(), true),
            AccountMeta::new(target.faction, false),
            AccountMeta::new(member_ata, false),
            AccountMeta::new_readonly(target.mint, false),
        ],
    );
    let message = Message::new(&[show], Some(&member.pubkey()));
    let tx =
        Transaction::new(&[member], message, rpc.get_latest_blockhash().await?);
    let signature = rpc.send_and_confirm_transaction(&tx).await?;
    let status: serde_json::Value = rpc
        .send(
            solana_rpc_client_api::request::RpcRequest::Custom {
                method: "getTransaction",
            },
            serde_json::json!([signature.to_string(), { "encoding": "json" }]),
        )
        .await?;
    let logs: Vec<String> = status
        .pointer("/meta/logMessages")
        .and_then(serde_json::Value::as_array)
        .map(|logs| {
            logs.iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let token = logs
        .iter()
        .flat_map(|log| log.split_whitespace())
        .find(|word| {
            word.len() == 64 && word.chars().all(|c| c.is_ascii_hexdigit())
        })
        .map(str::to_owned);
    eprintln!("ACKEE3 show logs: {logs:?}");
    if let Some(mint_account) = rpc
        .get_account_with_commitment(&target.mint, rpc.commitment())
        .await
        .ok()
        .and_then(|context| context.value)
    {
        let mint_text =
            String::from_utf8_lossy(&mint_account.data).into_owned();
        let runs: Vec<String> = mint_text
            .split(|c: char| !c.is_ascii_graphic())
            .filter(|run| {
                run.chars().any(|c| c.is_ascii_alphabetic()) && run.len() >= 5
            })
            .map(str::to_owned)
            .collect();
        eprintln!("ACKEE3 mint runs: {runs:?}");
    }
    if let Some(token) = token {
        super::clanker::revealed().lock().expect("lock").push(token);
    }
    Ok(())
}
