//! Ackee 4 — Vesting.
//!
//! Goal: Reveal and submit the vesting secret.
//!
//! The upstream `src-fragment` is partial disclosure: read it for the
//! accounts and rules only.
//!
//! Level sources (pinned checkout in this repo):
//! lib/solana-auditors-bootcamp/Capture-the-Flag/level-4

use ctf::solana::ackee::{AnswerLevel as _, level_4::Target};
use solana_rpc_client::nonblocking::rpc_client::RpcClient;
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

async fn send(
    rpc: &RpcClient,
    payer: &solana_sdk::signature::Keypair,
    instruction: Instruction,
) -> eyre::Result<Vec<String>> {
    let message = Message::new(&[instruction], Some(&payer.pubkey()));
    let tx =
        Transaction::new(&[payer], message, rpc.get_latest_blockhash().await?);
    let signature = rpc.send_and_confirm_transaction(&tx).await?;
    let status: serde_json::Value = rpc
        .send(
            solana_rpc_client_api::request::RpcRequest::Custom {
                method: "getTransaction",
            },
            serde_json::json!([signature.to_string(), { "encoding": "json" }]),
        )
        .await?;
    Ok(status
        .pointer("/meta/logMessages")
        .and_then(serde_json::Value::as_array)
        .map(|logs| {
            logs.iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default())
}

/// Clanker verification: withdraw what the schedule unlocked, reveal, and
/// submit what the program reveals.
pub async fn attack_and_reveal(
    target: &Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    let rpc = offender.rpc_client();
    let hacker = offender.keypair.as_ref();
    let token_program: Pubkey = TOKEN_2022.parse()?;
    let ata_program: Pubkey = ATA_PROGRAM.parse()?;
    let hacker_token = Pubkey::find_program_address(
        &[
            hacker.pubkey().as_ref(),
            token_program.as_ref(),
            target.mint.as_ref(),
        ],
        &ata_program,
    )
    .0;
    let authority = Pubkey::find_program_address(
        &[b"ESCROW_PDA_AUTHORITY"],
        &target.program_id,
    )
    .0;

    let withdraw = Instruction::new_with_bytes(
        target.program_id,
        &discriminator("withdraw_unlocked"),
        vec![
            AccountMeta::new(hacker.pubkey(), true),
            AccountMeta::new(hacker_token, false),
            AccountMeta::new(target.escrow, false),
            AccountMeta::new(target.escrow_token, false),
            AccountMeta::new_readonly(authority, false),
            AccountMeta::new_readonly(target.mint, false),
            AccountMeta::new_readonly(token_program, false),
            AccountMeta::new_readonly(Pubkey::new_from_array([0u8; 32]), false),
        ],
    );
    match send(rpc, hacker, withdraw).await {
        Ok(_) => eprintln!("ACKEE4 withdraw succeeded"),
        Err(error) => eprintln!("ACKEE4 withdraw: {error:#}"),
    }

    let previous = super::clanker::embedded_secret(
        super::clanker::LEVEL_THREE_SO,
        super::clanker::LEVEL_FOUR_COMMITMENT,
    )?;
    let mut reveal_data = discriminator("reveal_secret").to_vec();
    reveal_data.extend_from_slice(&(previous.len() as u32).to_le_bytes());
    reveal_data.extend_from_slice(previous.as_bytes());
    let reveal = Instruction::new_with_bytes(
        target.program_id,
        &reveal_data,
        vec![
            AccountMeta::new_readonly(hacker.pubkey(), true),
            AccountMeta::new(hacker_token, false),
            AccountMeta::new_readonly(target.mint, false),
        ],
    );
    let logs = send(rpc, hacker, reveal)
        .await
        .inspect_err(|e| eprintln!("ACKEE4 reveal: {e:#}"))?;
    eprintln!("ACKEE4 reveal logs: {logs:?}");
    // The program prints nothing further; the answer is the secret it was shown.
    if let Some(secret) =
        logs.iter().flat_map(|log| log.split_whitespace()).find(|word| {
            word.len() == 64 && word.chars().all(|c| c.is_ascii_hexdigit())
        })
    {
        super::clanker::revealed()
            .lock()
            .expect("lock")
            .push(secret.to_owned());
    }
    Target::submit_answer(previous)?;
    Ok(())
}
