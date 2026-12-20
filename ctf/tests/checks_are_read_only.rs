//! A level check decides whether the level is solved and runs on every
//! pass, including the ones where the attack has not landed yet. It must
//! never change the level: a check that spends or moves state can make an
//! unsolved level impossible to solve without redeploying it.

use alloy::{primitives::U256, providers::Provider as _};
use ctf::{
    Level as _, Roles,
    ethereum::ethernaut::{lvl09_king, lvl20_denial, lvl26_double_entry_point},
};
use std::time::Duration;
use tokio::process::Command;

async fn owned_anvil() -> eyre::Result<(tokio::process::Child, String)> {
    let reservation = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    let port = reservation.local_addr()?.port();
    drop(reservation);
    let child = Command::new("anvil")
        .args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let url = format!("http://127.0.0.1:{port}");
    let roles = Roles::new(&url)?;
    for _ in 0..200 {
        if roles.provider().get_block_number().await.is_ok() {
            return Ok((child, url));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err(eyre::eyre!("owned Anvil never answered RPC on {url}"))
}

/// The number of transactions the deployer has sent; a read-only check
/// leaves it alone.
async fn deployer_nonce(roles: &Roles) -> eyre::Result<u64> {
    use alloy::providers::Provider as _;
    Ok(roles.provider().get_transaction_count(roles.deployer.address()).await?)
}

#[tokio::test]
async fn king_check_leaves_the_throne_alone() -> eyre::Result<()> {
    let (_anvil, url) = owned_anvil().await?;
    let roles = Roles::new(&url)?;
    let king = lvl09_king::Target::set_up(&roles).await?;

    let before = deployer_nonce(&roles).await?;
    assert!(!king.check(&roles).await?, "a fresh King is unsolved");

    assert_eq!(
        deployer_nonce(&roles).await?,
        before,
        "the King check must not send the 10 ETH bid"
    );
    assert!(
        !king.check(&roles).await?,
        "an unsolved King must stay checkable and unsolved"
    );
    Ok(())
}

#[tokio::test]
async fn denial_check_leaves_the_funds_alone() -> eyre::Result<()> {
    let (_anvil, url) = owned_anvil().await?;
    let roles = Roles::new(&url)?;
    let denial = lvl20_denial::Target::set_up(&roles).await?;

    let before = deployer_nonce(&roles).await?;
    assert!(!denial.check(&roles).await?, "a fresh Denial is unsolved");

    assert_eq!(
        deployer_nonce(&roles).await?,
        before,
        "the Denial check must not withdraw for real"
    );
    assert!(
        !denial.check(&roles).await?,
        "an unsolved Denial must stay checkable and unsolved"
    );
    Ok(())
}

#[tokio::test]
async fn double_entry_point_check_leaves_the_vault_alone() -> eyre::Result<()> {
    let (_anvil, url) = owned_anvil().await?;
    let roles = Roles::new(&url)?;
    let level = lvl26_double_entry_point::Target::set_up(&roles).await?;

    use lvl26_double_entry_point::{DoubleEntryPoint, LegacyToken};
    let instance = DoubleEntryPoint::new(
        level.double_entry_point,
        roles.provider().clone(),
    );
    let legacy = instance.delegatedFrom().call().await?;
    let vault = instance.cryptoVault().call().await?;
    let balance = |roles: &Roles| {
        let provider = roles.provider().clone();
        async move {
            LegacyToken::new(legacy, provider)
                .balanceOf(vault)
                .call()
                .await
                .map(|balance| balance.to::<u128>())
        }
    };
    let before = balance(&roles).await?;
    assert!(before > 0, "the vault starts holding the legacy token");

    assert!(
        !level.check(&roles).await?,
        "a fresh DoubleEntryPoint is unsolved"
    );

    assert_eq!(
        balance(&roles).await?,
        before,
        "the check must not sweep the legacy token for real"
    );
    Ok(())
}

#[tokio::test]
async fn spent_dev_accounts_are_refilled() -> eyre::Result<()> {
    let (_anvil, url) = owned_anvil().await?;
    let roles = Roles::new(&url)?;
    let offender = roles.offender.address();
    let before = roles.provider().get_balance(offender).await?;
    roles
        .provider()
        .raw_request::<_, ()>(
            "anvil_setBalance".into(),
            (offender, U256::from(6u128)),
        )
        .await?;
    assert_eq!(
        roles.provider().get_balance(offender).await?,
        U256::from(6u128)
    );

    let topped_up = roles.top_up_dev_balances(before).await?;

    assert_eq!(topped_up, vec![offender], "only the drained account");
    assert_eq!(roles.provider().get_balance(offender).await?, before);
    assert!(roles.top_up_dev_balances(before).await?.is_empty());
    Ok(())
}
