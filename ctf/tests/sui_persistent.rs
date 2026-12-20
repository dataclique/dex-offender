#![cfg(feature = "sui")]

//! The persistent Sui track: a genesis that pre-funds the persisted
//! offender is created exactly once, and level deployment against an
//! already-running network keeps every level the chain still serves.

use ctf::sui::{SuiBoard, SuiLocalnet, SuiOffender, deploy};

#[test]
fn persistent_genesis_is_created_once_and_never_rewritten() -> eyre::Result<()>
{
    let scratch = std::env::temp_dir()
        .join(format!("dex-offender-sui-genesis-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir(&scratch)?;
    let network_dir = scratch.join("sui-localnet");
    let template_dir = scratch.join("template-only");
    std::fs::create_dir(&template_dir)?;
    let offender_path = scratch.join("offender.json");
    let result = (|| -> eyre::Result<()> {
        let offender = SuiOffender::load_or_create(&offender_path)?;

        let template = deploy::genesis_template(
            &template_dir,
            &[offender.address.parse()?],
        )?;
        assert!(
            template.contains(&offender.address),
            "the genesis template must pre-fund the persisted offender"
        );

        assert!(
            deploy::ensure_genesis_at(&network_dir, &offender)?,
            "a missing network directory must get a fresh genesis"
        );
        let config = network_dir.join("network.yaml");
        let first = std::fs::read(&config)?;

        std::fs::write(config.with_extension("yaml.marker"), "keep me")?;
        assert!(
            !deploy::ensure_genesis_at(&network_dir, &offender)?,
            "an existing network directory must be left alone"
        );
        assert_eq!(std::fs::read(&config)?, first, "config must not change");
        assert!(
            config.with_extension("yaml.marker").exists(),
            "nothing in the directory may be removed"
        );
        assert!(
            !scratch.join("sui-localnet.genesis.yaml").exists(),
            "the per-run genesis template must not survive"
        );
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&scratch);
    result
}

#[test]
fn genesis_creates_a_missing_state_directory() -> eyre::Result<()> {
    let scratch = std::env::temp_dir()
        .join(format!("dex-offender-sui-genesis-fresh-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    // Nothing below the scratch root exists yet, as in a fresh checkout.
    let network_dir = scratch.join("missing").join(".sui").join("sui-localnet");
    let offender_path = scratch.join("offender.json");
    let result = (|| -> eyre::Result<()> {
        let offender = SuiOffender::load_or_create(&offender_path)?;
        assert!(
            deploy::ensure_genesis_at(&network_dir, &offender)?,
            "a network directory that does not exist yet must get a fresh genesis"
        );
        assert!(
            network_dir.join("network.yaml").exists(),
            "the genesis config must land inside the created directory"
        );
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&scratch);
    result
}

#[tokio::test]
async fn deploying_twice_keeps_every_served_level() -> eyre::Result<()> {
    let (localnet, roles) =
        SuiLocalnet::start_with_roles().await.expect("localnet with roles");
    let result = async {
        let mut board = SuiBoard::default();
        let first = deploy::deploy_board(&localnet, &roles, &mut board).await?;
        assert_eq!(
            first.deployed,
            [
                "lets_ctf_check_in",
                "mysten_lootboxes",
                "mysten_sabotage_arena",
                "mysten_moving_window"
            ],
            "a fresh board deploys every level in order"
        );
        assert!(first.kept.is_empty());
        let deployed_board = board.clone();

        let second =
            deploy::deploy_board(&localnet, &roles, &mut board).await?;
        assert!(
            second.deployed.is_empty(),
            "levels the chain still serves must not be published again: {:?}",
            second.deployed
        );
        assert_eq!(second.kept, first.deployed);
        assert_eq!(board, deployed_board, "kept levels keep their ids");

        for (name, package) in [
            (
                "check_in",
                board.lets_ctf_check_in.as_ref().expect("check_in").package,
            ),
            (
                "lootboxes",
                board.mysten_lootboxes.as_ref().expect("lootboxes").package,
            ),
            (
                "arena",
                board.mysten_sabotage_arena.as_ref().expect("arena").package,
            ),
            (
                "window",
                board.mysten_moving_window.as_ref().expect("window").package,
            ),
        ] {
            assert!(
                localnet.serves_package(&package).await?,
                "the chain must serve the kept {name} package {package}"
            );
        }
        Ok(())
    }
    .await;
    localnet.teardown().await.expect("teardown");
    result
}
