//! Role accounts for the local anvil chain (alloy-based).
//!
//! Each actor has a [`DynProvider`] whose wallet defaults to that actor.
//! Each actor wallet registers only its own signer;
//! [`Roles::provider`] keeps the deployer default for challenge setup.

use alloy::{
    network::{EthereumWallet, TransactionBuilder},
    primitives::{Address, U256},
    providers::{DynProvider, Provider, ProviderBuilder},
    rpc::types::TransactionRequest,
    signers::local::PrivateKeySigner,
};
use std::sync::Arc;

pub const ANVIL_HTTP: &str = "http://127.0.0.1:8545";

pub type ProviderT = DynProvider;

/// One role's handle: its role-default provider and address.
#[derive(Clone)]
pub struct Actor {
    provider: Arc<ProviderT>,
    address: Address,
}

impl Actor {
    pub fn new(provider: Arc<ProviderT>, address: Address) -> Self {
        Self { provider, address }
    }

    pub fn address(&self) -> Address {
        self.address
    }

    pub fn provider(&self) -> &Arc<ProviderT> {
        &self.provider
    }

    /// Whether `to` would accept a plain ETH transfer of `value` wei from
    /// this role, as a simulated call that changes nothing on the chain.
    /// Errors when the transfer would revert.
    pub async fn probe_transfer(
        &self,
        to: Address,
        value: U256,
    ) -> eyre::Result<()> {
        let tx = TransactionRequest::default()
            .with_from(self.address)
            .with_to(to)
            .with_value(value);
        self.provider.call(tx).await?;
        Ok(())
    }

    /// Send a plain ETH transfer to `to` for `value` wei, signed by this
    /// role's registered signer. Errors if the receipt reports failure.
    pub async fn transfer(&self, to: Address, value: U256) -> eyre::Result<()> {
        let tx = TransactionRequest::default()
            .with_from(self.address)
            .with_to(to)
            .with_value(value);
        let receipt =
            self.provider.send_transaction(tx).await?.get_receipt().await?;
        if !receipt.status() {
            return Err(eyre::eyre!(
                "transfer from {} to {} reverted",
                self.address,
                to
            ));
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct Roles {
    provider: Arc<ProviderT>,
    pub deployer: Actor,
    pub some_user: Actor,
    pub offender: Actor,
}

impl Roles {
    /// The three canonical Anvil accounts (see the README table). These are
    /// the well-known public anvil dev keys.
    pub fn new(url: &str) -> eyre::Result<Self> {
        let deployer_key = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
        let some_user_key = "0x59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d";
        let offender_key = "0x2a871d0798f97d79848a013d4936a73bf4cc922c825d33c1cf7073dff6d409c6";

        let deployer: PrivateKeySigner = deployer_key.parse()?;
        let some_user: PrivateKeySigner = some_user_key.parse()?;
        let offender: PrivateKeySigner = offender_key.parse()?;

        let mut wallet = EthereumWallet::new(deployer.clone());
        wallet.register_signer(some_user.clone());
        wallet.register_signer(offender.clone());

        let provider = |wallet: EthereumWallet| -> eyre::Result<ProviderT> {
            // Failed pre-broadcast attempts must not reserve a cached nonce
            // and leave subsequent sequential transactions behind a gap.
            let provider = ProviderBuilder::new()
                .disable_recommended_fillers()
                .with_gas_estimation()
                .with_blob_gas_estimation()
                .with_simple_nonce_management()
                .fetch_chain_id()
                .wallet(wallet)
                .connect_http(url.parse()?)
                .erased();
            Ok(provider)
        };
        let actor = |signer: &PrivateKeySigner| -> eyre::Result<Actor> {
            let provider = provider(EthereumWallet::new(signer.clone()))?;
            Ok(Actor::new(Arc::new(provider), signer.address()))
        };
        let setup_provider = Arc::new(provider(wallet)?);
        let deployer = actor(&deployer)?;
        let some_user = actor(&some_user)?;
        let offender = actor(&offender)?;
        Ok(Roles { provider: setup_provider, deployer, some_user, offender })
    }

    pub fn provider(&self) -> &Arc<ProviderT> {
        &self.provider
    }

    /// Bring the three well-known Anvil accounts back to at least `min`
    /// wei each and return the accounts that were topped up. Playing a level
    /// spends ETH, so accounts would otherwise run dry after enough passes
    /// and fail with "insufficient funds" on levels they used to afford.
    pub async fn top_up_dev_balances(
        &self,
        min: U256,
    ) -> eyre::Result<Vec<Address>> {
        let mut topped_up = Vec::new();
        for actor in [&self.deployer, &self.some_user, &self.offender] {
            if self.provider.get_balance(actor.address()).await? >= min {
                continue;
            }
            self.provider
                .raw_request::<_, ()>(
                    "anvil_setBalance".into(),
                    (actor.address(), min),
                )
                .await?;
            topped_up.push(actor.address());
        }
        Ok(topped_up)
    }

    /// Give the three well-known Anvil accounts no code and return the ones
    /// that had some. On a mainnet fork those addresses hold code on the
    /// real chain, and a contract check (ERC-721's receiver hook, for one)
    /// then treats these key-owned accounts as contracts.
    pub async fn clear_dev_account_code(&self) -> eyre::Result<Vec<Address>> {
        let mut cleared = Vec::new();
        for actor in [&self.deployer, &self.some_user, &self.offender] {
            if self.provider.get_code_at(actor.address()).await?.is_empty() {
                continue;
            }
            self.provider
                .raw_request::<_, ()>(
                    "anvil_setCode".into(),
                    (actor.address(), String::from("0x")),
                )
                .await?;
            cleared.push(actor.address());
        }
        Ok(cleared)
    }
}
