//! Helpers for the clanker's solvability checks. They are not part of the
//! practice runner: attacks that need a contract deploy it from the
//! `some_user` role so the practice account keeps the transaction budget a
//! level checks.

use ctf::Roles;

/// The roles of the chain under attack, as the runner addresses it.
pub fn roles() -> eyre::Result<Roles> {
    let url = std::env::var("ATTACK_RPC_URL")
        .unwrap_or_else(|_| ctf::ANVIL_HTTP.to_owned());
    Roles::new(&url)
}
