//! Ethernaut 37 — ImpersonatorTwo.
//!
//! Goal: the contract must hold no ETH: become admin, unlock, withdraw.
//!
//! https://github.com/ethernaut/blob/d05643a/contracts/src/levels/ImpersonatorTwo.sol

use alloy::{
    primitives::{Address, B256, Bytes, U256, address, hex, keccak256},
    signers::{
        SignerSync,
        k256::{Scalar, elliptic_curve::PrimeField},
        local::PrivateKeySigner,
    },
};
use async_trait::async_trait;
use ctf::Actor;
use ctf::ethereum::ethernaut::lvl37_impersonator_two::*;

const OWNER: Address = address!("03E2cf81BBE61D1fD1421aFF98e8605a5A9e953a");
const ADMIN: Address = address!("ADa4aFfe581d1A31d7F75E1c5a3A98b2D4C40f68");
/// The factory's two signatures share this `r`.
const SHARED_R: &str =
    "e5648161e95dbf2bfc687b72b745269fa906031e2108118050aba59524a23c40";
const LOCK_S: &str =
    "70026fc30e4e02a15468de57155b080f405bd5b88af05412a9c3217e028537e3";
const ADMIN_S: &str =
    "4c3ac03b268ae1d2aca1201e8a936adf578a8b95a49986d54de87cd0ccb68a79";

pub struct Exploit;

fn scalar(bytes: [u8; 32]) -> Option<Scalar> {
    Scalar::from_repr(bytes.into()).into_option()
}

/// `ECDSA.toEthSignedMessageHash(abi.encodePacked(message))`.
fn signed_message(message: &str) -> B256 {
    keccak256(
        [
            b"\x19Ethereum Signed Message:\n32",
            keccak256(message.as_bytes()).as_slice(),
        ]
        .concat(),
    )
}

/// The signing key behind two signatures made with one nonce.
fn recover_key(lock: B256, admin: B256, r: Scalar) -> Option<PrivateKeySigner> {
    let z1 = scalar(lock.0)?;
    let z2 = scalar(admin.0)?;
    let first = scalar(hex::decode(LOCK_S).expect("hex").try_into().ok()?)?;
    let second = scalar(hex::decode(ADMIN_S).expect("hex").try_into().ok()?)?;
    for (s1, s2) in
        [(first, second), (-first, second), (first, -second), (-first, -second)]
    {
        let k = (z1 - z2) * (s1 - s2).invert().into_option()?;
        let r_inv = r.invert().into_option()?;
        for k in [k, -k] {
            for d in [(s1 * k - z1) * r_inv, (s1 * k + z1) * r_inv] {
                if let Ok(signer) =
                    PrivateKeySigner::from_slice(d.to_bytes().as_slice())
                    && signer.address() == OWNER
                {
                    return Some(signer);
                }
            }
        }
    }
    None
}

#[async_trait]
impl ctf::Exploit for Exploit {
    type Target = Target;

    async fn attack(
        self,
        target: &Self::Target,
        offender: &Actor,
    ) -> eyre::Result<()> {
        let provider = offender.provider();
        let contract = ImpersonatorTwo::new(target.address, provider.clone());
        let me = offender.address();

        // The factory signed the lock message and the admin message with the
        // same nonce: same `r`. Two signatures over different messages from
        // one nonce give away the key.
        let owner = recover_key(
            signed_message("lock0"),
            signed_message(&format!("admin1{ADMIN}")),
            scalar(
                hex::decode(SHARED_R)?
                    .try_into()
                    .map_err(|_| eyre::eyre!("r is 32 bytes"))?,
            )
            .ok_or_else(|| eyre::eyre!("r is not below the curve order"))?,
        )
        .ok_or_else(|| {
            eyre::eyre!("the factory signatures do not share a nonce")
        })?;
        let sign = |message: String| -> eyre::Result<Bytes> {
            Ok(owner
                .sign_hash_sync(&signed_message(&message))?
                .as_bytes()
                .into())
        };

        let nonce: U256 = contract.nonce().call().await?;
        contract
            .setAdmin(sign(format!("admin{nonce}{me}"))?, me)
            .from(me)
            .send()
            .await?
            .watch()
            .await?;

        let nonce = nonce + U256::from(1u8);
        contract
            .switchLock(sign(format!("lock{nonce}"))?)
            .from(me)
            .send()
            .await?
            .watch()
            .await?;

        contract.withdraw().from(me).send().await?.watch().await?;
        Ok(())
    }
}
