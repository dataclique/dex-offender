//! Clanker verification: lets-ctf check_in is solvable on an isolated
//! localnet, and its check flips exactly when the attack lands.
#![cfg(feature = "sui")]

use ctf::sui::{SuiLocalnet, lets_ctf::check_in};

#[tokio::test]
async fn check_in_is_solvable() -> eyre::Result<()> {
    let (localnet, roles) =
        SuiLocalnet::start_with_roles().await.expect("localnet with roles");
    let result = async {
        let target = check_in::set_up(&localnet, &roles).await?;
        assert!(
            !check_in::check(&target, &localnet).await?,
            "a fresh level is unsolved"
        );

        attack::sui::lets_ctf::hack_check_in::attack(
            &target,
            &roles.offender,
            &localnet,
        )
        .await?;

        let after = check_in::read(&target, &localnet).await?;
        assert_eq!(after.ture_num, 1, "one successful get_flag");
        assert!(
            check_in::check(&target, &localnet).await?,
            "the check must report the level solved"
        );
        Ok(())
    }
    .await;
    localnet.teardown().await.expect("teardown");
    result
}
