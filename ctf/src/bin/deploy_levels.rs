//! Publish the levels onto the practice chains. Each chain has its own
//! target and assumes its node is already running; `devenv up` starts the
//! nodes and runs the matching deployment once the node answers.

use ctf::Roles;
use eyre::{WrapErr, eyre};
use std::time::Duration;
use tokio::time::timeout;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let chain =
        parse_chain(&args.iter().map(String::as_str).collect::<Vec<_>>())?;
    if matches!(chain, Chain::SolanaReset) {
        return reset_level_one().await;
    }
    if matches!(chain, Chain::Ethereum | Chain::All) {
        deploy_ethereum().await?;
    }
    if matches!(chain, Chain::Solana | Chain::All) {
        deploy_solana().await?;
    }
    #[cfg(feature = "sui")]
    if matches!(chain, Chain::SuiGenesis) {
        return sui_genesis();
    }
    #[cfg(feature = "sui")]
    if matches!(chain, Chain::Sui) {
        deploy_sui().await?;
    }
    Ok(())
}

/// Create the persistent Sui network's genesis unless it already has one.
#[cfg(feature = "sui")]
fn sui_genesis() -> eyre::Result<()> {
    let created = ctf::sui::deploy::ensure_genesis()?;
    let dir = ctf::sui::deploy::state_dir().display().to_string();
    if created {
        println!(
            "Sui network genesis created in {dir}; it pre-funds the persisted offender"
        );
    } else {
        println!(
            "Sui network genesis already present in {dir}; left untouched"
        );
    }
    Ok(())
}

/// Deploy the Sui levels onto the running persistent localnet, keeping
/// every level the chain still serves.
#[cfg(feature = "sui")]
async fn deploy_sui() -> eyre::Result<()> {
    println!("Setting up Sui CTFs...");
    let url = ctf::sui::deploy::rpc_url()?;
    let report = ctf::sui::deploy::deploy_persistent(
        std::path::Path::new("ctfs.json"),
        &url,
    )
    .await?;
    for name in &report.deployed {
        println!("deployed {name}");
    }
    for name in &report.kept {
        println!("kept {name} (already served by {url})");
    }
    println!("Sui levels ready on {url}; saved to ctfs.json under \"sui\"");
    Ok(())
}

/// Deploy the Ackee Bootcamp levels onto the persistent Solana localnet.
async fn deploy_solana() -> eyre::Result<()> {
    println!("Setting up Solana CTFs...");
    let url = ctf::solana::rpc::rpc_url()?;
    let keypair_path = ctf::solana::rpc::keypair_path();
    let offender =
        ctf::solana::rpc::deploy_level_one(&url, &keypair_path).await?;
    println!(
        "Ancient Vault ready at {}",
        ctf::solana::ackee::level_1::PROGRAM_ID
    );
    println!("RPC: {url}");
    println!("Offender: {}", offender.pubkey());
    println!("Offender keypair: {}", keypair_path.display());
    let actors = ctf::solana::ackee::AckeeActors::load_or_create(
        &ctf::solana::rpc::ackee_actors_path(),
    )?;
    ctf::solana::ackee::deploy_levels_two_to_five(
        offender.rpc_client(),
        offender.keypair.as_ref(),
        &actors,
    )
    .await?;
    println!("Ackee levels 1-5 ready. Play with: cargo run");
    Ok(())
}

/// Clear Ancient Vault's on-chain state. A wrong `access_vault` attempt
/// creates the vault account and every later attempt fails, so the level
/// needs a reset on the persistent chain.
async fn reset_level_one() -> eyre::Result<()> {
    let url = ctf::solana::rpc::rpc_url()?;
    let offender = ctf::solana::SolActor::from_file(
        &url,
        ctf::solana::rpc::keypair_path(),
    )?;
    let rpc = offender.rpc_client();
    let target = ctf::solana::ackee::level_1::Target::from_rpc(rpc).await?;
    ctf::solana::rpc::reset_account(rpc, &target.vault_pda()).await?;
    println!(
        "Ancient Vault state cleared at {}; the level can be attempted again.",
        target.vault_pda()
    );
    Ok(())
}

/// Deploy the Ethereum levels onto the running practice Anvil. The chain
/// itself, including any mainnet fork, belongs to that Anvil.
async fn deploy_ethereum() -> eyre::Result<()> {
    // Non-secret override for isolated deployment runs; practice uses 8545.
    let url = match std::env::var("DEPLOY_RPC_URL") {
        Ok(url) if !url.is_empty() => url,
        Ok(_) => return Err(eyre!("DEPLOY_RPC_URL must not be empty")),
        Err(std::env::VarError::NotPresent) => ctf::ANVIL_HTTP.to_owned(),
        Err(error) => return Err(error.into()),
    };
    println!("Setting up Ethereum CTFs on {url}...");
    let roles = Roles::new(&url)
        .wrap_err_with(|| format!("could not connect to the Anvil at {url}"))?;
    let cleared = Roles::clear_dev_account_code(&roles)
        .await
        .wrap_err_with(|| format!("could not reach the Anvil at {url}"))?;
    if !cleared.is_empty() {
        println!(
            "Cleared code the fork gives to {} well-known Anvil account(s)",
            cleared.len()
        );
    }
    let ethereum = timeout(
        Duration::from_secs(300),
        ctf::ethereum::set_up_ethereum(&roles),
    )
    .await
    .wrap_err("deployment did not finish within 300 seconds")??;
    println!("Saving levels to ctfs.json...");
    ctf::CTFs::save_ethereum(std::path::Path::new("ctfs.json"), &ethereum)?;
    println!("Deployment complete: ctfs.json saved.");
    Ok(())
}

/// What a deployment run covers; the default is every chain.
enum Chain {
    All,
    Ethereum,
    Solana,
    /// Deploy the Sui levels onto the running persistent localnet.
    #[cfg(feature = "sui")]
    Sui,
    /// Create the persistent Sui network's genesis once.
    #[cfg(feature = "sui")]
    SuiGenesis,
    /// Clear Ancient Vault's state so level 1 can be attempted again.
    SolanaReset,
}

fn parse_chain(args: &[&str]) -> eyre::Result<Chain> {
    eyre::ensure!(
        args.len() <= 2,
        "pass at most one chain: ethereum, solana, sui, or none for both"
    );
    let chain = match args {
        [] => return Ok(Chain::All),
        [single] => *single,
        [flag, value] => {
            eyre::ensure!(
                *flag == "--chain",
                "pass at most one chain: ethereum, solana, sui, or none for both"
            );
            *value
        }
        _ => unreachable!("bounded above"),
    };
    match chain {
        "ethereum" => Ok(Chain::Ethereum),
        "solana" => Ok(Chain::Solana),
        "solana-reset" => Ok(Chain::SolanaReset),
        #[cfg(feature = "sui")]
        "sui" => Ok(Chain::Sui),
        #[cfg(feature = "sui")]
        "sui-genesis" => Ok(Chain::SuiGenesis),
        #[cfg(feature = "sui")]
        other => Err(eyre!(
            "unknown target {other:?}; use ethereum, solana, solana-reset, sui, sui-genesis, or no flag for all chains"
        )),
        #[cfg(not(feature = "sui"))]
        other => Err(eyre!(
            "unknown target {other:?}; use ethereum, solana, solana-reset, or no flag for both chains"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arguments_deploy_every_chain() -> eyre::Result<()> {
        assert!(matches!(parse_chain(&[])?, Chain::All));
        Ok(())
    }

    #[test]
    fn chain_arguments_select_one_chain() -> eyre::Result<()> {
        assert!(matches!(parse_chain(&["ethereum"])?, Chain::Ethereum));
        assert!(matches!(parse_chain(&["solana"])?, Chain::Solana));
        assert!(matches!(parse_chain(&["solana-reset"])?, Chain::SolanaReset));
        #[cfg(feature = "sui")]
        assert!(matches!(parse_chain(&["sui"])?, Chain::Sui));
        #[cfg(feature = "sui")]
        assert!(matches!(parse_chain(&["sui-genesis"])?, Chain::SuiGenesis));
        #[cfg(feature = "sui")]
        assert!(matches!(parse_chain(&["--chain", "sui"])?, Chain::Sui));
        assert!(matches!(
            parse_chain(&["--chain", "ethereum"])?,
            Chain::Ethereum
        ));
        assert!(matches!(parse_chain(&["--chain", "solana"])?, Chain::Solana));
        Ok(())
    }

    #[test]
    fn unknown_or_extra_arguments_are_rejected() {
        assert!(parse_chain(&["cardano"]).is_err());
        assert!(parse_chain(&["ethereum", "solana"]).is_err());
        assert!(parse_chain(&["--chain"]).is_err());
    }
}
