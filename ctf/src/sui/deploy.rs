//! Deployment of the Sui levels onto a network the harness does not own
//! (the `devenv up` localnet), and the one-time genesis for that network.
//!
//! The network's state lives under `.sui/sui-localnet` and the offender
//! identity under `.sui/offender.json`; the genesis pre-funds that one
//! address, so no faucet is needed. Deployment is idempotent: a level
//! whose recorded package the chain still serves is kept as is, every
//! other level is published and recorded on the Sui board.

use std::path::{Path, PathBuf};

use eyre::WrapErr;
use sui_sdk_types::Address;

use super::{
    SuiActor, SuiBoard, SuiLocalnet, SuiOffender, SuiRoles, lets_ctf,
    mysten_ctf,
};

/// Localnet fullnode RPC (JSON-RPC and gRPC multiplexed); `SUI_RPC_URL`
/// overrides it for a network started elsewhere.
pub fn rpc_url() -> eyre::Result<String> {
    match std::env::var("SUI_RPC_URL") {
        Ok(url) if !url.is_empty() => Ok(url),
        Ok(_) => Err(eyre::eyre!("SUI_RPC_URL is empty")),
        Err(std::env::VarError::NotPresent) => {
            Ok(super::LOCALNET_RPC_URL.to_string())
        }
        Err(error) => Err(error.into()),
    }
}

/// Persistent Sui chain state directory (workspace-root anchored).
pub fn state_dir() -> PathBuf {
    super::sui_state_dir()
}

/// What one deployment run did, by level.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Deployed {
    /// Levels published by this run, in order.
    pub deployed: Vec<&'static str>,
    /// Levels the chain already served and this run left untouched.
    pub kept: Vec<&'static str>,
}

/// Create the genesis for the persistent network in `network_dir` unless
/// it already has one. Returns whether a genesis was created. An existing
/// directory is never modified: its chain state, solved levels and the
/// identity it funds outlive every `devenv up`.
pub fn ensure_genesis_at(
    network_dir: &Path,
    offender: &SuiOffender,
) -> eyre::Result<bool> {
    let config = network_dir.join("network.yaml");
    if config.exists() {
        return Ok(false);
    }
    let address: Address = offender
        .address
        .parse()
        .wrap_err("persisted offender address does not parse")?;
    let template = genesis_template_path(network_dir)?;
    eyre::ensure!(
        !template.exists(),
        "genesis template {} already exists; remove it first",
        template.display()
    );
    std::fs::create_dir_all(network_dir)?;
    let template_str = template
        .to_str()
        .ok_or_else(|| eyre::eyre!("template path is not valid utf-8"))?
        .to_string();
    let _text =
        write_genesis_template(&template_str, std::slice::from_ref(&address))?;

    let network = network_dir
        .to_str()
        .ok_or_else(|| eyre::eyre!("network dir is not valid utf-8"))?
        .to_string();
    std::fs::create_dir_all(network_dir)?;
    let genesis = super::sui_command()
        .args([
            "genesis",
            "-f",
            "--from-config",
            template_str.as_str(),
            "--working-dir",
            network.as_str(),
        ])
        .output()?;
    let _ = std::fs::remove_file(&template);
    if !genesis.status.success() {
        return Err(eyre::eyre!(
            "sui genesis failed: {}{}",
            String::from_utf8_lossy(&genesis.stdout),
            String::from_utf8_lossy(&genesis.stderr)
        ));
    }
    eyre::ensure!(config.exists(), "sui genesis wrote no {}", config.display());
    Ok(true)
}

/// The genesis config template for a network in `network_dir`: a fresh
/// sui template whose `accounts:` section pre-funds exactly `addresses`.
/// Written to a sibling file the caller removes after genesis.
pub fn genesis_template(
    network_dir: &Path,
    addresses: &[Address],
) -> eyre::Result<String> {
    let path = genesis_template_path(network_dir)?;
    let path = path
        .to_str()
        .ok_or_else(|| eyre::eyre!("template path is not valid utf-8"))?
        .to_string();
    write_genesis_template(&path, addresses)
}

fn genesis_template_path(network_dir: &Path) -> eyre::Result<PathBuf> {
    let name = network_dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            eyre::eyre!(
                "network dir {} has no file name",
                network_dir.display()
            )
        })?;
    Ok(network_dir.with_file_name(format!("{name}.genesis.yaml")))
}

/// Write the sui genesis template at `path`, pre-funding `addresses`;
/// returns the text written.
fn write_genesis_template(
    path: &str,
    addresses: &[Address],
) -> eyre::Result<String> {
    let write = super::sui_command()
        .args(["genesis", "--write-config", path])
        .output()?;
    if !write.status.success() {
        return Err(eyre::eyre!(
            "sui genesis --write-config {} failed with {}: {}{}",
            path,
            write.status,
            String::from_utf8_lossy(&write.stdout),
            String::from_utf8_lossy(&write.stderr)
        ));
    }
    let base = std::fs::read_to_string(path)?;
    let injected =
        super::inject_accounts(&base, addresses).map_err(eyre::Report::from)?;
    std::fs::write(path, &injected)?;
    Ok(injected)
}

/// Create the persistent network's genesis unless it already has one,
/// funding the persisted offender. Returns whether it was created.
pub fn ensure_genesis() -> eyre::Result<bool> {
    let offender = SuiOffender::load_default()?;
    ensure_genesis_at(&state_dir(), &offender)
}

/// Bring `board` in line with the chain: publish every level that is
/// missing or whose recorded package the chain no longer serves, and keep
/// the rest untouched. Levels publish in a fixed order so a failure names
/// the level that stopped the run.
pub async fn deploy_board(
    localnet: &SuiLocalnet,
    roles: &SuiRoles,
    board: &mut SuiBoard,
) -> eyre::Result<Deployed> {
    let mut report = Deployed::default();

    macro_rules! level {
        ($field:ident, $name:literal, $set_up:path) => {{
            let served = match &board.$field {
                Some(target) => {
                    localnet.serves_package(&target.package).await?
                }
                None => false,
            };
            if served {
                report.kept.push($name);
            } else {
                board.$field = Some($set_up(localnet, roles).await?);
                report.deployed.push($name);
            }
        }};
    }

    level!(lets_ctf_check_in, "lets_ctf_check_in", lets_ctf::check_in::set_up);
    level!(mysten_lootboxes, "mysten_lootboxes", mysten_ctf::lootboxes::set_up);
    level!(
        mysten_sabotage_arena,
        "mysten_sabotage_arena",
        mysten_ctf::sabotage_arena::set_up
    );
    level!(
        mysten_moving_window,
        "mysten_moving_window",
        mysten_ctf::moving_window::set_up
    );
    Ok(report)
}

/// Attach to the network at `url` with the persisted offender, which must
/// hold gas there: the levels publish from one key and check the offender's
/// objects, so the offender plays every role on the persistent network.
pub async fn attach_with_roles(
    url: &str,
) -> eyre::Result<(SuiLocalnet, SuiRoles)> {
    let localnet = SuiLocalnet::attach(url).await?;
    let offender = SuiOffender::load_default()?;
    let offender = offender.to_actor(&localnet)?;
    let balance = offender.gas_balance().await?;
    eyre::ensure!(
        balance > 0,
        "offender {} holds no gas on {url}; the network's genesis must pre-fund it (remove {} and run devenv up again)",
        offender.address,
        state_dir().display()
    );
    let actor = || SuiActor {
        address: offender.address,
        signing_key: offender.signing_key.clone(),
        seed: offender.seed,
        client: localnet.client(),
    };
    let roles = SuiRoles { deployer: actor(), some_user: actor(), offender };
    Ok((localnet, roles))
}

/// Load the board from `board_path`; a missing file is an empty board.
pub fn load_board(board_path: &Path) -> eyre::Result<SuiBoard> {
    match std::fs::read_to_string(board_path) {
        Ok(text) => SuiBoard::decode(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(SuiBoard::default())
        }
        Err(error) => Err(error)
            .wrap_err_with(|| format!("read board {}", board_path.display())),
    }
}

/// Deploy against the network at `url` and save the board back, keeping
/// every level the chain still serves.
pub async fn deploy_persistent(
    board_path: &Path,
    url: &str,
) -> eyre::Result<Deployed> {
    let (localnet, roles) = attach_with_roles(url).await?;
    let mut board = load_board(board_path)?;
    let report = deploy_board(&localnet, &roles, &mut board).await?;
    board.save(board_path)?;
    Ok(report)
}
