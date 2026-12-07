//! Generated interface for the Bootcamp Level 2 program (Monster Battle).
//!
//! Anchor generates crate-root references and uses Solana 2 types. Keep it in
//! its own crate so those types do not collide with the runner's Solana SDK.

anchor_gen::generate_cpi_interface!(
    idl_path = "../../lib/solana-auditors-bootcamp/Capture-the-Flag/level-2/target/idl/level_2.json"
);

impl std::fmt::Debug for state::Explorer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Explorer")
            .field("mana", &self.mana)
            .field("health", &self.health)
            .field("experience", &self.experience)
            .field("monsters_defeated", &self.monsters_defeated)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn explorer_debug_shows_account_fields() {
        let explorer = super::state::Explorer {
            mana: 1,
            health: 2,
            experience: 3,
            monsters_defeated: 4,
        };
        assert_eq!(
            format!("{explorer:?}"),
            "Explorer { mana: 1, health: 2, experience: 3, monsters_defeated: 4 }"
        );
    }
}
