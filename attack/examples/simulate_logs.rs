//! Build an anchor-client request without sending it, then simulate it and
//! print the program logs. Nothing is committed to the chain.
//!
//! `offender.rpc_client()` is solana-rpc-client 4.x, while anchor-client 1.2.2
//! builds its `Transaction` on solana-transaction 3.x. The 4.x client rejects
//! that type, so simulate through `program.rpc()`: the client anchor-client
//! holds matches its own transaction type.

use anchor_client::{
    Client, Cluster, Signer,
    anchor_lang::solana_program::{pubkey::Pubkey, system_program},
};
use solana_sdk::signature::Keypair;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    use ctf::solana::ackee::level_1::{accounts::AccessVault, instruction};

    let payer = std::sync::Arc::new(Keypair::new());
    let program_id: Pubkey = ctf::solana::ackee::level_1::PROGRAM_ID.parse()?;
    let client = Client::new(Cluster::Localnet, payer.clone());
    let program = client.program(program_id)?;

    let accounts = AccessVault {
        explorer: payer.pubkey(),
        ancient_vault: Pubkey::new_unique(),
        system_program: system_program::ID,
    };
    let tx = program
        .request()
        .accounts(accounts)
        .args(instruction::AccessVault { _pin: 0 })
        .signed_transaction()
        .await?;

    let simulated = program.rpc().simulate_transaction(&tx).await?.value;
    println!("err: {:?}", simulated.err);
    for line in simulated.logs.unwrap_or_default() {
        println!("{line}");
    }
    Ok(())
}
