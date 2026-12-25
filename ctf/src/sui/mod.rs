//! Sui chain core: localnet lifecycle, genesis-funded roles, and level
//! contracts, mirroring the EVM/Solana harness cores.
//!
//! Role keys are generated in-harness (ed25519) and their Sui addresses
//! derived locally (`blake2b256(0x00 ‖ pubkey)`); the network genesis
//! is generated from a template whose `accounts:` section pre-funds
//! exactly those addresses — no faucet service, no CLI keystore, no
//! secret-bearing output. The localnet runs the official `sui` CLI as a
//! child process with everything under `.tmp/sui-localnet-<run>` (git-ignored,
//! exclusively owned). Reads go through the official SDK's gRPC client.
//! The live lifecycle tests always run: they need the dev-shell `sui`
//! binary (or `SUI_BIN`).

use blake2::Blake2bVar;
use blake2::digest::{Update, VariableOutput};
use ed25519_consensus::SigningKey;
use eyre::WrapErr;
use rand::rngs::OsRng;
use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use sui_sdk_types::Address;

/// Default localnet fullnode RPC (JSON-RPC and gRPC multiplexed).
pub const LOCALNET_RPC_URL: &str = "http://127.0.0.1:9000";

/// Gas (MIST) each role receives at genesis.
const ROLE_GAS_MIST: u64 = 30_000_000_000_000;

/// Ways a genesis template can be malformed.
#[derive(Debug, PartialEq)]
pub enum GenesisTemplateError {
    MissingAccountsHeader,
    DuplicateAccountsHeaders(usize),
}

impl std::fmt::Display for GenesisTemplateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GenesisTemplateError::MissingAccountsHeader => {
                write!(f, "genesis template has no accounts: header")
            }
            GenesisTemplateError::DuplicateAccountsHeaders(n) => {
                write!(f, "genesis template has {n} accounts: headers (want 1)")
            }
        }
    }
}

impl std::error::Error for GenesisTemplateError {}

/// Derive a Sui address from an ed25519 signing key:
/// `blake2b256(0x00 ‖ pubkey)` — the documented Ed25519 derivation
/// (scheme flag 0x00). Returns a typed error; correctness is exercised
/// by the live lifecycle test (a wrong derivation would read as a zero
/// gRPC balance after genesis pre-funding).
/// Every address identifier embedded in a compiled module (the set of
/// package addresses it references, including its own).
pub fn address_identifiers(module_bytes: &[u8]) -> eyre::Result<Vec<Address>> {
    let module = move_binary_format::CompiledModule::deserialize_with_defaults(
        module_bytes,
    )
    .map_err(|e| eyre::eyre!("deserialize move module: {e:?}"))?;
    Ok(module
        .address_identifiers
        .iter()
        .map(|a| Address::new(a.as_slice().try_into().expect("32 bytes")))
        .collect())
}

/// The module's original SELF address (before any zeroing) — the
/// package's published id.
pub fn original_self_address(module_bytes: &[u8]) -> eyre::Result<Address> {
    use move_binary_format::internals::ModuleIndex as _;
    let module = move_binary_format::CompiledModule::deserialize_with_defaults(
        module_bytes,
    )
    .map_err(|e| eyre::eyre!("deserialize move module: {e:?}"))?;
    let addr_idx =
        module.module_handles[module.self_handle_idx().into_index()].address;
    let addr = module.address_identifiers[addr_idx.into_index()];
    Ok(Address::new(addr.as_slice().try_into().expect("32 bytes")))
}

/// Rewrite one embedded address identifier `from` → `to`. Returns a
/// typed error when `from` is not referenced, so a dependency-rewrite
/// can never silently no-op.
pub fn rewrite_address(
    module_bytes: &[u8],
    from: Address,
    to: Address,
) -> eyre::Result<Vec<u8>> {
    let mut module =
        move_binary_format::CompiledModule::deserialize_with_defaults(
            module_bytes,
        )
        .map_err(|e| eyre::eyre!("deserialize move module: {e:?}"))?;
    let target =
        move_core_types::account_address::AccountAddress::new(*to.inner());
    let source =
        move_core_types::account_address::AccountAddress::new(*from.inner());
    let mut hits = 0;
    for addr in &mut module.address_identifiers {
        if *addr == source {
            *addr = target;
            hits += 1;
        }
    }
    if hits == 0 {
        return Err(eyre::eyre!(
            "address {from} not referenced by this module"
        ));
    }
    let mut out = Vec::with_capacity(module_bytes.len());
    module
        .serialize(&mut out)
        .map_err(|e| eyre::eyre!("serialize move module: {e}"))?;
    Ok(out)
}

/// Rewrite a compiled module's SELF address to zero — the canonical
/// fresh-publish form. Packages whose upstream authors checked in a
/// `Published.toml` (testnet `original-id`) compile with that concrete
/// self-address embedded, which raw PTB publish rejects
/// (`PUBLISH_ERROR_NON_ZERO_ADDRESS`: modules must self-address 0x0).
/// Only the self module handle's address changes; code and external
/// dependencies (0x1/0x2/…) are untouched.
pub fn zero_self_address(module_bytes: &[u8]) -> eyre::Result<Vec<u8>> {
    use move_binary_format::internals::ModuleIndex;
    let mut module =
        move_binary_format::CompiledModule::deserialize_with_defaults(
            module_bytes,
        )
        .map_err(|e| eyre::eyre!("deserialize move module: {e:?}"))?;
    // self_handle_idx() always returns the first module handle
    let self_idx = module.self_handle_idx();
    let addr_idx =
        module.module_handles[self_idx.into_index()].address.into_index();
    module.address_identifiers[addr_idx] =
        move_core_types::account_address::AccountAddress::ZERO;
    let mut out = Vec::with_capacity(module_bytes.len());
    module
        .serialize(&mut out)
        .map_err(|e| eyre::eyre!("serialize move module: {e}"))?;
    Ok(out)
}

fn derive_address(key: &SigningKey) -> eyre::Result<Address> {
    let mut hasher =
        Blake2bVar::new(32).map_err(|e| eyre::eyre!("blake2b init: {e:?}"))?;
    hasher.update(&[0x00]);
    hasher.update(&key.verification_key().to_bytes());
    let mut out = [0u8; 32];
    hasher
        .finalize_variable(&mut out)
        .map_err(|e| eyre::eyre!("blake2b finalize: {e:?}"))?;
    Ok(Address::new(out))
}

/// Convert whole SUI to MIST at the production boundary used by funding
/// helpers. Overflow surfaces as a typed error.
pub fn sui_to_mist(amount_sui: u64) -> eyre::Result<u64> {
    amount_sui
        .checked_mul(1_000_000_000)
        .ok_or_else(|| eyre::eyre!("amount {amount_sui} SUI overflows MIST"))
}

/// Terminate the owned localnet child, returning an error when the
/// process cannot be confirmed dead. Scratch deletion is the CALLER's
/// job and must only happen after this returns Ok — a failed stop
/// preserves artifacts.
fn stop_child(child: &mut Child, reason: &str) -> eyre::Result<()> {
    child.kill().map_err(|e| {
        eyre::eyre!("{reason}: kill failed ({e}); scratch preserved")
    })?;
    child.wait().map_err(|e| {
        eyre::eyre!("{reason}: wait failed ({e}); scratch preserved")
    })?;
    Ok(())
}

/// The `sui` binary (dev-shell provided; overridable via SUI_BIN).
pub(crate) fn sui_command() -> Command {
    let bin = std::env::var("SUI_BIN").unwrap_or_else(|_| "sui".into());
    Command::new(bin)
}

/// Absolute scratch path for one owned localnet run, anchored at the
/// workspace root (cwd-independent). The name is unique per call, so a
/// directory left behind by an interrupted run never blocks the next one.
fn scratch_path() -> eyre::Result<PathBuf> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| {
            eyre::eyre!("system clock is before the unix epoch: {error}")
        })?
        .as_nanos();
    Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(format!(".tmp/sui-localnet-{}-{nanos}", std::process::id())))
}

/// Insert pre-funded accounts into a genesis template's `accounts:`
/// section (right after the header line, preserving the dev account).
/// Malformed templates (missing or duplicate `accounts:` headers)
/// return a typed error instead of silently mis-funding.
pub(crate) fn inject_accounts(
    template: &str,
    accounts: &[Address],
) -> Result<String, GenesisTemplateError> {
    let headers =
        template.lines().filter(|l| l.trim_end() == "accounts:").count();
    match headers {
        1 => {}
        0 => return Err(GenesisTemplateError::MissingAccountsHeader),
        n => return Err(GenesisTemplateError::DuplicateAccountsHeaders(n)),
    }
    let mut out = String::with_capacity(template.len() + accounts.len() * 96);
    for line in template.lines() {
        out.push_str(line);
        out.push('\n');
        if line.trim_end() == "accounts:" {
            for address in accounts {
                out.push_str(&format!(
                    "  - address: \"{address}\"\n    gas_amounts:\n      - {ROLE_GAS_MIST}\n"
                ));
            }
        }
    }
    Ok(out)
}

/// One role's handle: a signing key (with its raw seed for the CLI
/// signer wrapper), its derived address, and a gRPC client. Keys stay
/// in-harness; nothing secret is printed or persisted beyond this
/// process.
pub struct SuiActor {
    pub address: Address,
    pub signing_key: SigningKey,
    pub seed: [u8; 32],
    client: sui_rpc::Client,
}

impl SuiActor {
    /// Total SUI gas balance (MIST) for this role, via gRPC.
    pub async fn gas_balance(&self) -> eyre::Result<u128> {
        use sui_rpc::proto::sui::rpc::v2::GetBalanceRequest;
        let mut state = self.client.clone().state_client();
        let mut request = GetBalanceRequest::const_default();
        request.owner = Some(self.address.to_string());
        request.coin_type = Some("0x2::sui::SUI".to_string());
        let response = state.get_balance(request).await?;
        let balance = response
            .into_inner()
            .balance
            .and_then(|b| b.balance)
            .ok_or_else(|| eyre::eyre!("no balance returned"))?;
        Ok(u128::from(balance))
    }
}

/// Three roles mirroring the EVM/Solana harnesses.
pub struct SuiRoles {
    pub deployer: SuiActor,
    pub some_user: SuiActor,
    pub offender: SuiActor,
}

/// Result of a successful publish transaction.
#[derive(Debug, Clone)]
pub struct PublishOutcome {
    /// The immutable package object id.
    pub package: String,
    /// Every object created by the transaction (UpgradeCap, package,
    /// and any module `init` state), with their owner kinds
    /// (proto `owner::OwnerKind` values).
    pub created: Vec<CreatedObject>,
}

/// One created object from publish effects.
#[derive(Debug, Clone)]
pub struct CreatedObject {
    /// Object id as a `0x`-prefixed hex string.
    pub id: String,
    /// Proto `owner::OwnerKind` value from the transaction effects.
    /// `Unknown` (0) when the object carries no owner, which is how the
    /// immutable package appears.
    pub owner_kind: i32,
}

/// Which created objects can be the published package.
///
/// The effects carry no type for created objects and the package has no
/// owner, so the candidates are the created objects without one.
#[derive(Debug, PartialEq)]
enum PackageChoice {
    /// Exactly one created object has no owner.
    Known(String),
    /// No created object lacks an owner.
    Missing,
    /// More than one lacks an owner; the chain must say which is a package.
    Candidates(Vec<String>),
}

fn package_candidates(created: &[CreatedObject]) -> PackageChoice {
    use sui_rpc::proto::sui::rpc::v2::owner::OwnerKind;
    let mut unowned = created
        .iter()
        .filter(|object| object.owner_kind == OwnerKind::Unknown as i32)
        .map(|object| object.id.clone());
    let Some(first) = unowned.next() else {
        return PackageChoice::Missing;
    };
    let rest: Vec<String> = unowned.collect();
    if rest.is_empty() {
        PackageChoice::Known(first)
    } else {
        PackageChoice::Candidates(std::iter::once(first).chain(rest).collect())
    }
}

/// Addresses of the packages a compiled module links to: the addresses of
/// its module handles (which include friend declarations) except its own.
pub fn linked_addresses(module_bytes: &[u8]) -> eyre::Result<Vec<Address>> {
    use move_binary_format::internals::ModuleIndex as _;
    let module = move_binary_format::CompiledModule::deserialize_with_defaults(
        module_bytes,
    )
    .map_err(|e| eyre::eyre!("deserialize move module: {e:?}"))?;
    let self_address =
        module.module_handles[module.self_handle_idx().into_index()].address;
    let linked = module
        .module_handles
        .iter()
        .map(|handle| handle.address)
        .filter(|address| *address != self_address)
        .map(|address| module.address_identifiers[address.into_index()])
        .map(|address| {
            Address::new(address.as_slice().try_into().expect("32 bytes"))
        })
        .collect();
    Ok(linked)
}

/// Reject a module that links to a package missing from `dependencies`.
fn ensure_dependencies_cover(
    modules: &[Vec<u8>],
    dependencies: &[Address],
) -> eyre::Result<()> {
    for module in modules {
        for address in linked_addresses(module)? {
            eyre::ensure!(
                dependencies.contains(&address),
                "a published module links to {address}, which is missing from the dependencies {dependencies:?}"
            );
        }
    }
    Ok(())
}

/// Whether a chain object is a published package.
fn is_package(object: &sui_sdk_types::Object) -> bool {
    matches!(object.data(), sui_sdk_types::ObjectData::Package(_))
}

impl PublishOutcome {
    /// The first created object owned as `kind` (proto OwnerKind),
    /// excluding the package itself.
    pub fn created_with_owner(&self, kind: i32) -> Option<&str> {
        self.created
            .iter()
            .find(|object| {
                object.owner_kind == kind && object.id != self.package
            })
            .map(|object| object.id.as_str())
    }
}

/// A running local Sui network. Owned mode spawns and tears down the
/// child process; attached mode connects to an externally managed
/// network (devenv up) and never stops or removes anything.
pub struct SuiLocalnet {
    child: Option<Child>,
    dir: PathBuf,
    client: sui_rpc::Client,
    torn_down: bool,
}

impl SuiLocalnet {
    /// Generate three in-harness role keys, derive their addresses,
    /// generate a genesis template pre-funding them, run genesis +
    /// localnet, wait for RPC readiness, and confirm every role balance
    /// is positive via gRPC.
    pub async fn start_with_roles() -> eyre::Result<(Self, SuiRoles)> {
        let dir = scratch_path()?;
        // Exclusive ownership: the scratch must not exist at all — a
        // pre-existing path (even empty, even a symlink) is not ours to
        // regenerate or recursively delete.
        if dir.symlink_metadata().is_ok() {
            return Err(eyre::eyre!(
                "scratch {} already exists; remove it first",
                dir.display()
            ));
        }
        std::fs::create_dir_all(dir.parent().unwrap_or(&dir))?;
        std::fs::create_dir(&dir)?;
        let cleanup_dir = || {
            let _ = std::fs::remove_dir_all(&dir);
        };

        let scratch = dir
            .to_str()
            .ok_or_else(|| {
                eyre::eyre!("scratch path {} is not valid utf-8", dir.display())
            })?
            .to_string();

        // three role keys, addresses derived in-harness
        let mut keys: Vec<(SigningKey, [u8; 32])> = (0..3)
            .map(|_| {
                let mut seed = [0u8; 32];
                rand::RngCore::fill_bytes(&mut OsRng, &mut seed);
                (SigningKey::from(seed), seed)
            })
            .collect();
        let mut addresses = Vec::with_capacity(3);
        for (key, _) in &keys {
            addresses.push(derive_address(key)?);
        }

        // genesis template pre-funding exactly the role addresses; the
        // template lives OUTSIDE the scratch dir so `genesis -f` never
        // wipes it, and is created fresh per run (exclusively ours).
        let template_path = Self::template_path(&dir);
        if template_path.symlink_metadata().is_ok() {
            cleanup_dir();
            return Err(eyre::eyre!(
                "template {} already exists; remove it first",
                template_path.display()
            ));
        }
        // full cleanup from here on: template + scratch together
        let cleanup_all = || {
            let _ = std::fs::remove_file(&template_path);
            let _ = std::fs::remove_dir_all(&dir);
        };
        let template_str = template_path
            .to_str()
            .ok_or_else(|| eyre::eyre!("template path is not valid utf-8"))?
            .to_string();
        let write = sui_command()
            .args(["genesis", "--write-config", template_str.as_str()])
            .output()?;
        if !write.status.success() {
            cleanup_all();
            return Err(eyre::eyre!(
                "sui genesis --write-config failed: {}",
                String::from_utf8_lossy(&write.stderr)
            ));
        }
        let template = std::fs::read_to_string(&template_path)?;
        std::fs::write(
            &template_path,
            inject_accounts(&template, &addresses)
                .map_err(eyre::Report::from)?,
        )?;

        let genesis = sui_command()
            .args([
                "genesis",
                "-f",
                "--from-config",
                template_str.as_str(),
                "--working-dir",
                scratch.as_str(),
            ])
            .output()?;
        if !genesis.status.success() {
            // genesis failed before any child started; scratch is ours
            cleanup_all();
            return Err(eyre::eyre!(
                "sui genesis failed: {}{}",
                String::from_utf8_lossy(&genesis.stdout),
                String::from_utf8_lossy(&genesis.stderr)
            ));
        }

        // The node's output goes to a file so a failed start can say why.
        let node_log = dir.join("node.log");
        // A port of this node's own, so a practice localnet keeps serving on
        // the default one while a test network runs beside it.
        let reservation = std::net::TcpListener::bind(("127.0.0.1", 0))?;
        let rpc_port = reservation.local_addr()?.port();
        drop(reservation);
        let rpc_url = format!("http://127.0.0.1:{rpc_port}");
        let rpc_port = rpc_port.to_string();

        let mut child = sui_command()
            .args([
                "start",
                "--network.config",
                scratch.as_str(),
                "--fullnode-rpc-port",
                rpc_port.as_str(),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::from(std::fs::File::create(&node_log)?))
            .spawn()?;
        let why = || {
            std::fs::read_to_string(&node_log)
                .map(|log| {
                    let lines: Vec<&str> = log.lines().collect();
                    let start = lines.len().saturating_sub(15);
                    lines[start..].join("\n")
                })
                .unwrap_or_default()
        };

        // readiness: the gRPC client can read a checkpoint
        let deadline = Instant::now() + Duration::from_secs(180);
        let client = loop {
            if let Some(status) = child.try_wait()? {
                let reason = format!(
                    "localnet exited during startup with {status} at {rpc_url}:\n{}",
                    why()
                );
                // confirmed termination; the scratch is ours to remove
                cleanup_all();
                return Err(eyre::eyre!("{reason}"));
            }
            if Instant::now() > deadline {
                let reason = format!(
                    "localnet rpc at {rpc_url} never became ready:\n{}",
                    why()
                );
                // confirmed termination FIRST; scratch survives a failed stop
                let stop = stop_child(&mut child, &reason);
                if stop.is_ok() {
                    cleanup_all();
                }
                stop?;
                return Err(eyre::eyre!("{reason}"));
            }
            if let Ok(client) = sui_rpc::Client::new(rpc_url.as_str()) {
                let mut ledger = client.clone().ledger_client();
                if ledger
                    .get_checkpoint(
                        sui_rpc::proto::sui::rpc::v2::GetCheckpointRequest::const_default(),
                    )
                    .await
                    .is_ok()
                {
                    break client;
                }
            }
            tokio::time::sleep(Duration::from_millis(1500)).await;
        };

        let localnet =
            Self { child: Some(child), dir, client, torn_down: false };

        let (deployer_key, deployer_seed) = keys.remove(0);
        let (user_key, user_seed) = keys.remove(0);
        let (offender_key, offender_seed) = keys.remove(0);
        let roles = SuiRoles {
            deployer: SuiActor {
                address: addresses[0],
                signing_key: deployer_key,
                seed: deployer_seed,
                client: localnet.client(),
            },
            some_user: SuiActor {
                address: addresses[1],
                signing_key: user_key,
                seed: user_seed,
                client: localnet.client(),
            },
            offender: SuiActor {
                address: addresses[2],
                signing_key: offender_key,
                seed: offender_seed,
                client: localnet.client(),
            },
        };

        // funding verification: every derived address must hold its
        // genesis gas (this is the end-to-end derivation check)
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let mut all_funded = true;
            for actor in [&roles.deployer, &roles.some_user, &roles.offender] {
                if actor.gas_balance().await? == 0 {
                    all_funded = false;
                }
            }
            if all_funded {
                break;
            }
            if Instant::now() > deadline {
                let _ = localnet.teardown().await;
                return Err(eyre::eyre!(
                    "role genesis funding not observed within 60s (derivation or genesis failed)"
                ));
            }
            tokio::time::sleep(Duration::from_millis(1500)).await;
        }

        Ok((localnet, roles))
    }

    /// The object `id` as the chain serves it right now. `Ok(None)` means
    /// the chain does not serve it yet; a served object that fails to
    /// decode is an error.
    async fn read_object(
        &self,
        id: &str,
    ) -> eyre::Result<Option<sui_sdk_types::Object>> {
        use sui_rpc::field::{FieldMask, FieldMaskUtil};
        use sui_rpc::proto::sui::rpc::v2::GetObjectRequest;

        let mut client = self.client();
        let mut ledger = client.ledger_client();
        let mut request = GetObjectRequest::const_default();
        request.object_id = Some(id.to_owned());
        request.read_mask =
            Some(FieldMask::from_paths(["bcs.value".to_string()]));
        let Ok(response) = ledger.get_object(request).await else {
            return Ok(None);
        };
        let Some(raw) = response
            .into_inner()
            .object
            .and_then(|object| object.bcs)
            .and_then(|bcs| bcs.value)
        else {
            return Ok(None);
        };
        let object = bcs::from_bytes(&raw).map_err(|error| {
            eyre::eyre!("deserialize object {id}: {error:?}")
        })?;
        Ok(Some(object))
    }

    /// Whether the chain currently serves `id` as a package object.
    pub async fn serves_package(&self, id: &Address) -> eyre::Result<bool> {
        Ok(matches!(
            self.read_object(&id.to_string()).await?,
            Some(object) if is_package(&object)
        ))
    }

    /// The candidate that the chain reports as a package object.
    async fn package_among(
        &self,
        candidates: &[String],
        created: &[CreatedObject],
    ) -> eyre::Result<String> {
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            for id in candidates {
                let served = self.read_object(id).await?;
                if matches!(served.as_ref(), Some(object) if is_package(object))
                {
                    return Ok(id.clone());
                }
            }
            eyre::ensure!(
                std::time::Instant::now() < deadline,
                "publish created no readable package among {candidates:?}; created: {created:?}"
            );
            tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
        }
    }

    /// Wait until the chain serves the freshly published package.
    ///
    /// A transaction that depends on a package published a moment earlier
    /// fails its input check until the chain serves that package.
    async fn wait_for_package(&self, id: &str) -> eyre::Result<()> {
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            let served = self.read_object(id).await?;
            if matches!(served.as_ref(), Some(object) if is_package(object)) {
                return Ok(());
            }
            eyre::ensure!(
                std::time::Instant::now() < deadline,
                "published package {id} is not served by the chain yet"
            );
            tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
        }
    }

    /// Publish compiled Move modules (bytecode) as a package from the
    /// given role's key. Signing uses the in-harness key through the
    /// official sui-crypto signer. Returns the package id plus every
    /// object created by the publish transaction and any module `init`
    /// (e.g. shared challenge state), with ownership kinds.
    pub async fn publish(
        &self,
        role: &SuiActor,
        modules: Vec<Vec<u8>>,
        dependencies: Vec<Address>,
    ) -> eyre::Result<PublishOutcome> {
        use sui_rpc::proto::sui::rpc::v2::changed_object::IdOperation;
        use sui_transaction_builder::TransactionBuilder;

        let mut client = self.client();
        ensure_dependencies_cover(&modules, &dependencies)?;
        let mut builder = TransactionBuilder::new();
        let cap = builder.publish(modules, dependencies);
        // the publish result (UpgradeCap) must be consumed: transfer it
        // to the publishing role (the standard publish pattern)
        let recipient = builder.pure(&role.address);
        builder.transfer_objects(vec![cap], recipient);
        builder.set_sender(role.address);
        let transaction = builder
            .build(&mut client)
            .await
            .map_err(|e| eyre::eyre!("build publish transaction: {e}"))?;
        let effects = self.execute(role, transaction).await?;

        let status = effects
            .status
            .ok_or_else(|| eyre::eyre!("effects missing status"))?;
        if let Some(err) = status.error {
            return Err(eyre::eyre!("publish failed: {}", err));
        }
        // created objects: the UpgradeCap (address-owned), the package
        // (immutable → not address-owned), plus anything a module
        // `init` created (e.g. shared challenge state)
        let created: Vec<CreatedObject> = effects
            .changed_objects
            .iter()
            .filter(|changed| {
                changed.id_operation == Some(IdOperation::Created as i32)
            })
            .filter_map(|changed| {
                let id = changed.object_id.clone()?;
                Some(CreatedObject {
                    id,
                    owner_kind: changed
                        .output_owner
                        .as_ref()
                        .and_then(|owner| owner.kind)
                        .unwrap_or_default(),
                })
            })
            .collect();
        let package = match package_candidates(&created) {
            PackageChoice::Known(id) => id,
            PackageChoice::Candidates(candidates) => {
                self.package_among(&candidates, &created).await?
            }
            PackageChoice::Missing => {
                return Err(eyre::eyre!(
                    "publish created no package object; created: {created:?}"
                ));
            }
        };
        self.wait_for_package(&package).await?;
        Ok(PublishOutcome { package, created })
    }

    /// Sign a built `transaction` with `role`'s in-harness key and execute
    /// it. Returns the transaction effects, with their status and changed
    /// objects filled in; a failed transaction is returned as an error that
    /// carries the execution error rather than as failed effects.
    pub async fn execute(
        &self,
        role: &SuiActor,
        transaction: sui_sdk_types::Transaction,
    ) -> eyre::Result<sui_rpc::proto::sui::rpc::v2::TransactionEffects> {
        use sui_rpc::proto::sui::rpc::v2::{
            ExecuteTransactionRequest, Transaction as ProtoTransaction,
        };

        // sign with the in-harness ed25519 key: construct the CLI-style
        // `flag ‖ key` base64 encoding (flag 0x00 = ed25519) in memory
        let mut flagged = Vec::with_capacity(33);
        flagged.push(0x00);
        flagged.extend_from_slice(&role.seed);
        use base64::Engine as _;
        let encoded =
            base64::engine::general_purpose::STANDARD.encode(&flagged);
        let keypair = sui_crypto::simple::SimpleKeypair::from_base64(&encoded)
            .map_err(|e| eyre::eyre!("construct signer from role key: {e}"))?;
        use sui_crypto::SuiSigner as _;
        let signature = keypair
            .sign_transaction(&transaction)
            .map_err(|e| eyre::eyre!("sign transaction: {e}"))?;

        let mut client = self.client();
        let mut execution = client.execution_client();
        // request the effect fields callers read: whole-message masks for
        // status and changed_objects (the default mask omits them)
        use sui_rpc::field::{FieldMask, FieldMaskUtil};
        let mask = FieldMask::from_paths([
            "effects.status".to_string(),
            "effects.changed_objects".to_string(),
        ]);
        let mut request = ExecuteTransactionRequest::const_default()
            .with_transaction(ProtoTransaction::from(transaction))
            .with_signatures(vec![
                sui_rpc::proto::sui::rpc::v2::UserSignature::from(signature),
            ]);
        request.read_mask = Some(mask);
        let response =
            execution.execute_transaction(request).await?.into_inner();
        let executed = response.transaction.ok_or_else(|| {
            eyre::eyre!("execution response missing transaction")
        })?;
        let effects = executed
            .effects
            .ok_or_else(|| eyre::eyre!("execution response missing effects"))?;
        let status = effects
            .status
            .clone()
            .ok_or_else(|| eyre::eyre!("effects missing status"))?;
        if let Some(err) = status.error {
            return Err(eyre::eyre!("transaction failed: {}", err));
        }
        Ok(effects)
    }

    /// The shared gRPC client (cloneable).
    pub fn client(&self) -> sui_rpc::Client {
        self.client.clone()
    }

    /// The localnet scratch directory (removed on confirmed teardown).
    pub fn scratch_dir(&self) -> &Path {
        &self.dir
    }

    /// The per-run genesis template path (removed with the network). It sits
    /// next to the run's scratch directory, outside it, so `genesis -f`
    /// never wipes it.
    fn template_path(scratch: &Path) -> PathBuf {
        scratch.with_extension("ini")
    }

    /// Stop the network (confirmed) and remove the scratch directory
    /// plus the per-run genesis template.
    pub async fn teardown(mut self) -> eyre::Result<()> {
        if self.torn_down {
            return Ok(());
        }
        self.torn_down = true;
        let mut child = self
            .child
            .take()
            .ok_or_else(|| eyre::eyre!("localnet has no child process"))?;
        stop_child(&mut child, "localnet teardown")?;
        // the OS needs a moment to release the port; callers assert it
        tokio::time::sleep(Duration::from_secs(2)).await;
        std::fs::remove_dir_all(&self.dir)?;
        let _ = std::fs::remove_file(Self::template_path(&self.dir));
        Ok(())
    }

    /// Construct a test-only attached localnet (no child process).
    #[cfg(test)]
    fn attached_for_test(dir: PathBuf) -> Self {
        Self {
            child: None,
            dir,
            client: sui_rpc::Client::new(LOCALNET_RPC_URL)
                .expect("test client construction"),
            torn_down: false,
        }
    }

    /// Connect to an externally managed local Sui network (started by
    /// `devenv up` or `sui start`) without owning its lifecycle.
    /// Teardown and Drop on an attached handle never stop the network
    /// or remove its files.
    pub async fn attach(url: &str) -> eyre::Result<Self> {
        let client = sui_rpc::Client::new(url).map_err(|e| {
            eyre::eyre!(
                "cannot reach Sui localnet at {url} \
             (start it with devenv up or sui start): {e}"
            )
        })?;
        let mut ledger = client.clone().ledger_client();
        let health = ledger
            .get_checkpoint(
                sui_rpc::proto::sui::rpc::v2::GetCheckpointRequest::const_default(),
            )
            .await
            .map_err(|e| eyre::eyre!("Sui localnet at {url} is not healthy \
             (start it with devenv up or sui start): {e}"))?;
        let _ = health;
        Ok(Self { child: None, dir: sui_state_dir(), client, torn_down: false })
    }
}

impl Drop for SuiLocalnet {
    fn drop(&mut self) {
        if !self.torn_down {
            self.torn_down = true;
            // best-effort sync mirror of teardown for owned localnets;
            // attached localnets have nothing to stop or remove.
            if let Some(child) = self.child.as_mut()
                && stop_child(child, "localnet drop").is_ok()
                && self.dir.exists()
            {
                let _ = std::fs::remove_dir_all(&self.dir);
                let _ = std::fs::remove_file(Self::template_path(&self.dir));
            }
        }
    }
}

// Re-export the chain-agnostic Level/Exploit contracts so Sui level
// modules use the same shape as the other chains.
pub use crate::level::{Exploit, Level};

pub mod deploy;
pub mod lets_ctf;
pub mod mysten_ctf;

/// Deployed-Sui-level state mirrored into `ctfs.json` under `"sui"`.
#[derive(
    Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize,
)]
pub struct SuiBoard {
    /// Smoke fixture package id (proves the publish round-trip).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smoke: Option<SmokeTarget>,
    /// lets-ctf check_in level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lets_ctf_check_in: Option<lets_ctf::check_in::Target>,
    /// mysten-ctf sabotage_arena level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mysten_sabotage_arena: Option<mysten_ctf::sabotage_arena::Target>,
    /// mysten-ctf moving_window level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mysten_moving_window: Option<mysten_ctf::moving_window::Target>,
    /// mysten-ctf lootboxes level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mysten_lootboxes: Option<mysten_ctf::lootboxes::Target>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SmokeTarget {
    pub package: Address,
}

impl SuiBoard {
    pub fn from_file() -> eyre::Result<Self> {
        Self::decode(
            &std::fs::read_to_string("ctfs.json")
                .or_else(|_| std::fs::read_to_string("../ctfs.json"))?,
        )
    }

    /// Decode the `sui` section of a `ctfs.json` text; a board without one
    /// is the empty board.
    pub fn decode(text: &str) -> eyre::Result<Self> {
        let mut sections: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(text)?;
        match sections.remove("sui") {
            Some(sui) => Ok(serde_json::from_value(sui)?),
            None => Ok(Self::default()),
        }
    }

    /// Persist through the shared `ctfs.json` board, preserving every
    /// unrelated section (a load failure is an error, never a silent
    /// overwrite of other chains' state).
    pub fn save(&self, path: &Path) -> eyre::Result<()> {
        crate::save_board_section(path, "sui", serde_json::to_value(self)?)
    }
}

// ------------------------------------------------------------------
// Persistent localnet: one-time genesis with a persisted offender
// identity, attach-mode access for deploy and the runner.
// ------------------------------------------------------------------

/// Persistent offender identity file (workspace-root anchored).
fn offender_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../.sui/offender.json")
}

/// Persistent Sui chain state directory (workspace-root anchored).
pub(crate) fn sui_state_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../.sui/sui-localnet")
}

/// The persistent offender identity: an ed25519 seed (hex) and its
/// derived address, created once and never replaced.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct SuiOffender {
    /// ed25519 seed bytes, hex-encoded.
    pub seed: String,
    /// blake2b-derived Sui address for the seed.
    pub address: String,
}

impl SuiOffender {
    /// Load the persisted identity, creating the file on first use. An
    /// existing file always wins over regeneration; a malformed file
    /// is an error, never a silent replacement.
    pub fn load_or_create(path: &Path) -> eyre::Result<Self> {
        if path.exists() {
            let text = std::fs::read_to_string(path)?;
            return serde_json::from_str(&text)
                .wrap_err_with(|| format!("cannot parse {}", path.display()));
        }
        let mut seed = [0u8; 32];
        rand::RngCore::fill_bytes(&mut OsRng, &mut seed);
        let address = derive_address(&SigningKey::from(seed))?;
        let offender =
            Self { seed: hex::encode(seed), address: address.to_string() };
        if let Some(parent) =
            path.parent().filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent)?;
        }
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = match options.open(path) {
            Ok(file) => file,
            // The file appeared meanwhile: the persisted identity wins.
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let text = std::fs::read_to_string(path)?;
                return serde_json::from_str(&text).wrap_err_with(|| {
                    format!("cannot parse {}", path.display())
                });
            }
            Err(error) => {
                return Err(error).wrap_err_with(|| {
                    format!("cannot create {}", path.display())
                });
            }
        };
        file.write_all(&serde_json::to_vec(&offender)?)?;
        file.sync_all()?;
        Ok(offender)
    }

    /// Load the production offender identity.
    pub fn load_default() -> eyre::Result<Self> {
        Self::load_or_create(&offender_path())
    }

    /// The offender as a full signing actor against an attached
    /// localnet. The derived address must match the persisted one —
    /// a mismatch is a typed error, never a silent identity change.
    pub fn to_actor(&self, localnet: &SuiLocalnet) -> eyre::Result<SuiActor> {
        let seed: [u8; 32] = hex::decode(&self.seed)?
            .try_into()
            .map_err(|_| eyre::eyre!("offender seed is not 32 bytes"))?;
        let signing_key = SigningKey::from(seed);
        let address = derive_address(&signing_key)?;
        let persisted = self.address.parse::<Address>()?;
        eyre::ensure!(
            address == persisted,
            "offender identity file is inconsistent: derived {address} \
             but stored {}",
            self.address
        );
        Ok(SuiActor { address, signing_key, seed, client: localnet.client() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = "parameters:\n  a: 1\naccounts:\n  - address: \"0x100fbf7e48f5ee852cae131982e2ea9c40bfe7f25ba078ac1b5e70cedf3b7d56\"\n    gas_amounts:\n      - 30000000000000000\n";

    #[test]
    fn fund_amount_overflow_is_a_typed_error() {
        let err = sui_to_mist(u64::MAX).expect_err("must fail on overflow");
        assert!(
            err.to_string().contains("overflows MIST"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn converts_whole_sui_to_mist() {
        assert_eq!(sui_to_mist(1).unwrap(), 1_000_000_000);
        assert_eq!(sui_to_mist(0).unwrap(), 0);
    }

    #[test]
    fn derive_address_is_deterministic_and_key_dependent() {
        let seed_a = [7u8; 32];
        let seed_b = [8u8; 32];
        let a1 = derive_address(&SigningKey::from(seed_a)).unwrap();
        let a2 = derive_address(&SigningKey::from(seed_a)).unwrap();
        let b = derive_address(&SigningKey::from(seed_b)).unwrap();
        assert_eq!(a1, a2, "same key must derive the same address");
        assert_ne!(a1, b, "different keys must derive different addresses");
    }

    #[test]
    fn inject_accounts_keeps_dev_account_and_adds_roles() {
        let addr1 = Address::from_static(
            "0x0000000000000000000000000000000000000000000000000000000000000001",
        );
        let addr2 = Address::from_static(
            "0x0000000000000000000000000000000000000000000000000000000000000002",
        );
        let out =
            inject_accounts(TEMPLATE, &[addr1, addr2]).expect("valid template");
        assert!(out.contains("parameters:"), "template prefix preserved");
        assert!(out.contains("0x100fbf7e"), "dev account retained");
        assert!(out.contains(&addr1.to_string()), "role 1 injected");
        assert!(out.contains(&addr2.to_string()), "role 2 injected");
        let header = out.find("accounts:").expect("header");
        let role1 = out.find(&addr1.to_string()).expect("role 1");
        let dev = out.find("0x100fbf7e").expect("dev");
        assert!(header < role1 && role1 < dev, "injection order");
    }

    #[test]
    fn inject_accounts_rejects_missing_header() {
        let err = inject_accounts("parameters:\n  a: 1\n", &[])
            .expect_err("must fail");
        assert_eq!(err, GenesisTemplateError::MissingAccountsHeader);
        assert!(err.to_string().contains("no accounts: header"));
    }

    #[test]
    fn inject_accounts_rejects_duplicate_headers() {
        let malformed = format!("{TEMPLATE}accounts:\n");
        let err = inject_accounts(&malformed, &[]).expect_err("must fail");
        assert_eq!(err, GenesisTemplateError::DuplicateAccountsHeaders(2));
        assert!(err.to_string().contains("2 accounts: headers"));
    }

    // -- persistent offender identity contracts -------------------------

    /// An exclusively-owned scratch directory (create_dir fails if the
    /// name is taken, so nothing inside is ever pre-existing).
    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join(format!("dex-offender-sui-{name}-{}", std::process::id()));
        std::fs::create_dir(&dir).expect("exclusive scratch dir");
        dir
    }

    #[test]
    fn offender_identity_is_created_once_and_never_replaced() {
        let dir = scratch_dir("create-once");
        let path = dir.join("offender.json");
        let first = SuiOffender::load_or_create(&path).expect("first create");
        let second = SuiOffender::load_or_create(&path).expect("second load");
        assert_eq!(first.seed, second.seed, "identity must persist");
        assert_eq!(first.address, second.address, "address must persist");
        assert!(path.exists(), "identity file written");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_offender_identity_is_rejected_not_regenerated() {
        let dir = scratch_dir("corrupt");
        let path = dir.join("offender.json");
        std::fs::write(&path, "not json").unwrap();
        let outcome = SuiOffender::load_or_create(&path);
        assert!(outcome.is_err(), "corrupt identity must fail loudly");
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "not json",
            "corrupt file must be preserved, not overwritten"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    // -- persistent board save contract --------------------------------

    #[test]
    fn board_save_preserves_unrelated_sections() {
        let dir = scratch_dir("board-save");
        let path = dir.join("ctfs.json");
        std::fs::write(&path, r#"{"ethereum": {"levels": {"some": "entry"}}}"#)
            .unwrap();
        SuiBoard::default().save(&path).expect("save");
        let saved: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap())
                .unwrap();
        assert_eq!(
            saved["ethereum"]["levels"]["some"], "entry",
            "unrelated chain sections must survive a Sui board save"
        );
        assert!(saved.get("sui").is_some(), "the Sui section must be written");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sui_only_board_can_be_loaded() -> eyre::Result<()> {
        let dir = scratch_dir("sui-only-board");
        let path = dir.join("ctfs.json");
        let board = SuiBoard {
            smoke: Some(SmokeTarget {
                package: Address::from_static(
                    "0x0000000000000000000000000000000000000000000000000000000000000001",
                ),
            }),
            ..Default::default()
        };
        let outcome = (|| {
            board.save(&path)?;
            SuiBoard::decode(&std::fs::read_to_string(&path)?)
        })();
        std::fs::remove_dir_all(&dir)?;

        assert_eq!(outcome?, board);
        Ok(())
    }

    #[test]
    fn package_candidates_are_the_created_objects_without_an_owner() {
        use sui_rpc::proto::sui::rpc::v2::owner::OwnerKind;
        let object = |id: &str, kind: OwnerKind| CreatedObject {
            id: id.into(),
            owner_kind: kind as i32,
        };
        // Observed on a live publish: shared init state, the package with
        // no owner kind, and the address-owned UpgradeCap.
        let created = [
            object("shared", OwnerKind::Shared),
            object("package", OwnerKind::Unknown),
            object("cap", OwnerKind::Address),
        ];
        assert_eq!(
            package_candidates(&created),
            PackageChoice::Known("package".into())
        );
        assert_eq!(package_candidates(&created[..1]), PackageChoice::Missing);

        // Observed on a live sabotage_arena publish: two created objects
        // carry no owner, so ownership alone cannot name the package.
        let ambiguous = [
            object("package", OwnerKind::Unknown),
            object("cap", OwnerKind::Address),
            object("frozen", OwnerKind::Unknown),
        ];
        assert_eq!(
            package_candidates(&ambiguous),
            PackageChoice::Candidates(vec!["package".into(), "frozen".into()])
        );
    }

    #[test]
    fn linked_addresses_cover_every_package_but_the_module_itself()
    -> eyre::Result<()> {
        use crate::sui::mysten_ctf::lootboxes::USDC_MODULE;

        let linked = linked_addresses(USDC_MODULE)?;
        let std = Address::from_static(
            "0x0000000000000000000000000000000000000000000000000000000000000001",
        );
        let sui = Address::from_static(
            "0x0000000000000000000000000000000000000000000000000000000000000002",
        );
        assert!(
            linked.contains(&std) && linked.contains(&sui),
            "framework links are reported: {linked:?}"
        );
        assert!(
            !linked.contains(&original_self_address(USDC_MODULE)?),
            "the module's own address is not a link: {linked:?}"
        );
        Ok(())
    }

    #[test]
    fn publish_rejects_a_module_dependency_that_is_not_listed()
    -> eyre::Result<()> {
        use crate::sui::mysten_ctf::lootboxes::USDC_MODULE;

        let missing = ensure_dependencies_cover(&[USDC_MODULE.to_vec()], &[])
            .expect_err("no dependencies listed");
        assert!(
            missing.to_string().contains("missing from the dependencies"),
            "unexpected error: {missing}"
        );

        let listed = linked_addresses(USDC_MODULE)?;
        eyre::ensure!(!listed.is_empty(), "the USDC module links to packages");
        ensure_dependencies_cover(&[USDC_MODULE.to_vec()], &listed)
    }

    #[test]
    fn each_run_gets_its_own_scratch_path() -> eyre::Result<()> {
        let first = scratch_path()?;
        let second = scratch_path()?;
        assert_ne!(
            first, second,
            "an interrupted run's leftover must not block the next run"
        );
        let parent =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(".tmp");
        assert_eq!(first.parent(), Some(parent.as_path()));
        assert_eq!(
            SuiLocalnet::template_path(&first),
            first.with_extension("ini"),
            "the genesis template must belong to the same run"
        );
        assert_ne!(
            SuiLocalnet::template_path(&first),
            SuiLocalnet::template_path(&second)
        );
        Ok(())
    }

    // -- attached localnet lifecycle -----------------------------------

    #[tokio::test]
    async fn attached_localnet_drop_preserves_files() {
        let dir = scratch_dir("attach-drop");
        let sentinel = dir.join("network.yaml");
        std::fs::write(&sentinel, "sentinel").unwrap();

        let localnet = SuiLocalnet::attached_for_test(dir.clone());
        drop(localnet);

        assert!(
            sentinel.exists(),
            "attached localnet drop must not remove files"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn attach_to_unreachable_localnet_is_an_actionable_error() {
        // Port 0 is never bound; attach must fail with the endpoint
        // and a startup hint in the error.
        let outcome = SuiLocalnet::attach("http://127.0.0.1:0").await;
        let Err(error) = outcome else {
            panic!("attach to a dead endpoint must fail");
        };
        assert!(
            error.to_string().contains("http://127.0.0.1:0"),
            "error must name the unreachable endpoint: {error}"
        );
        assert!(
            error.to_string().contains("start"),
            "error must say how to start the chain: {error}"
        );
    }

    // -- offender-to-actor contracts ---------------------------------

    fn offender_with_known_seed() -> (SuiOffender, [u8; 32]) {
        let seed = [42u8; 32];
        let address = derive_address(&SigningKey::from(seed)).unwrap();
        (
            SuiOffender {
                seed: hex::encode(seed),
                address: address.to_string(),
            },
            seed,
        )
    }

    #[tokio::test]
    async fn to_actor_returns_a_signing_actor_with_the_stored_identity() {
        let (offender, seed) = offender_with_known_seed();
        let localnet = SuiLocalnet::attached_for_test(scratch_dir("to-actor"));
        let actor = offender
            .to_actor(&localnet)
            .expect("valid identity converts to an actor");
        let expected = derive_address(&SigningKey::from(seed)).unwrap();
        assert_eq!(actor.address, expected, "actor carries the identity");
        assert_eq!(actor.seed, seed, "actor carries the signing seed");
        let _ = std::fs::remove_dir_all(localnet.scratch_dir());
    }

    #[tokio::test]
    async fn to_actor_rejects_a_mismatched_stored_address() {
        let (mut offender, _) = offender_with_known_seed();
        // Store a valid but wrong address.
        let wrong = derive_address(&SigningKey::from([99u8; 32])).unwrap();
        offender.address = wrong.to_string();
        let localnet =
            SuiLocalnet::attached_for_test(scratch_dir("to-actor-mismatch"));
        let outcome = offender.to_actor(&localnet);
        assert!(
            outcome.is_err(),
            "a seed/address mismatch must be a typed error"
        );
        let _ = std::fs::remove_dir_all(localnet.scratch_dir());
    }
}
