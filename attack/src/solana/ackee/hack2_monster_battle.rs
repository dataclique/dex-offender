//! Ackee 2 — Monster Battle.
//!
//! Goal: Get `reveal_secret` to succeed for BOTH explorers — each needs
//! enough experience and monsters defeated, and the two supplied
//! secrets must match. The explorers start uninitialized; discovering
//! secret values `init_explorer` accepts and initializing both
//! explorers is the exploit.
//!
//! The upstream `src-fragment` is partial disclosure, NOT the compiled
//! source: it declares a different program id than the deployed one and
//! stubs `reveal_secret` ("Nothing to see here") with no checks. The
//! deployed `.so` and the IDL are the ground truth; read the fragment
//! for the game rules and state layout only.
//!
//! Level directory (src-fragment, IDL, tests, HINTS/ — progressive
//! spoilers):
//! https://github.com/Ackee-Blockchain/Solana-Auditors-Bootcamp/tree/bc0d25cce79b482599a2dde37c3fb112e17e9d0d/Capture-the-Flag/level-2

pub struct Exploit;

pub async fn attack(
    target: &ctf::solana::ackee::level_2::Target,
    offender: &ctf::solana::SolActor,
) -> eyre::Result<()> {
    // Persistent setup context: `target.user1` / `target.user2` are the
    // funded explorer identities (keypairs), and `target.explorer1` /
    // `target.explorer2` their PDAs. Discovering the secret values
    // `init_explorer` accepts is part of this exploit.

    // TODO: exploit the level
    let _ = (target, offender);
    Ok(())
}
