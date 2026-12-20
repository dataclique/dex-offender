#![cfg(feature = "sui")]

//! Sui Rust SDK boundary test: start an owned localnet and perform a real
//! read through the official MystenLabs/sui-rust-sdk client (latest
//! checkpoint through the gRPC LedgerService).

use ctf::sui::SuiLocalnet;
use sui_rpc::proto::sui::rpc::v2::GetCheckpointRequest;
use sui_rpc::proto::sui::rpc::v2::get_checkpoint_request::CheckpointId;

#[tokio::test]
async fn reads_latest_checkpoint_from_localnet() {
    let (localnet, _roles) =
        SuiLocalnet::start_with_roles().await.expect("localnet with roles");

    let mut client = localnet.client();

    // no checkpoint id = latest; default mask returns sequence + digest
    let mut ledger = client.ledger_client();
    let response = ledger
        .get_checkpoint(GetCheckpointRequest::const_default())
        .await
        .expect("grpc get_checkpoint call");
    let checkpoint = response.into_inner().checkpoint.expect("checkpoint body");
    let seq = checkpoint.sequence_number.expect("checkpoint sequence");
    println!("localnet latest checkpoint sequence: {seq}");
    // fresh localnet ticks checkpoints continuously; assert a real,
    // recently-genesis read rather than an exact sequence
    assert!(
        seq < 1000,
        "checkpoint read must come from fresh localnet, got {seq}"
    );
    let _ = CheckpointId::SequenceNumber(0); // api surface compile check

    localnet.teardown().await.expect("teardown");
}
