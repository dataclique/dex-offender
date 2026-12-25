//! lets-ctf check_in solution (clanker verification copy).
//!
//! `get_flag` checks `flag == sha3_256(bcs(flag_str.str) ++ github_id)`.
//! That is a hash the caller can compute, not a preimage to break: read the
//! shared string, hash it with any id, call `get_flag`. `ture_num` goes to 1.

use ctf::sui::lets_ctf::check_in::{self, Target};
use sha3::{Digest, Sha3_256};
use sui_sdk_types::{Address, Identifier};
use sui_transaction_builder::{Function, ObjectInput, TransactionBuilder};

pub async fn attack(
    target: &Target,
    offender: &ctf::sui::SuiActor,
    localnet: &ctf::sui::SuiLocalnet,
) -> eyre::Result<()> {
    let github_id = String::from("clanker");
    let mut client = localnet.client();
    for _ in 0..3 {
        let current = check_in::read(target, localnet).await?;
        let mut input = bcs::to_bytes(&current.str_).expect("string is bcs");
        input.extend_from_slice(github_id.as_bytes());
        let flag = Sha3_256::digest(&input).to_vec();

        let mut builder = TransactionBuilder::new();
        let flag = builder.pure(&flag);
        let github_id = builder.pure(&github_id);
        let flag_str = builder.object(ObjectInput::shared(
            target.flag_string,
            current.version,
            true,
        ));
        let random = builder.object(ObjectInput::shared(
            Address::from_static(
                "0x0000000000000000000000000000000000000000000000000000000000000008",
            ),
            1,
            false,
        ));
        builder.move_call(
            Function::new(
                target.package,
                Identifier::from_static("check_in"),
                Identifier::from_static("get_flag"),
            ),
            vec![flag, github_id, flag_str, random],
        );
        builder.set_sender(offender.address);
        builder.set_gas_budget(100_000_000);
        builder.set_gas_price(1_000);

        let transaction = builder
            .build(&mut client)
            .await
            .map_err(|e| eyre::eyre!("build get_flag transaction: {e}"))?;

        match localnet.execute(offender, transaction).await {
            Ok(effects) => {
                tokio::time::sleep(std::time::Duration::from_secs(4)).await;
                let after = check_in::read(target, localnet).await?;
                eprintln!(
                    "CHECKIN after: {:?} str {:?}",
                    after.ture_num, after.str_
                );
                return Ok(());
            }
            // The string rotates on every success and the object version
            // moves with it; reread and retry once on a version clash.
            Err(error) => eprintln!("get_flag attempt failed: {error}"),
        }
    }
    eyre::bail!("get_flag never succeeded")
}
