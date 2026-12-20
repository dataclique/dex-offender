//! Generated interface for the Bootcamp Level 2 program (Monster Battle).
//!
//! Anchor generates crate-root references and uses Solana 2 types. Keep it in
//! its own crate so those types do not collide with the runner's Solana SDK.

anchor_gen::generate_cpi_interface!(
    idl_path = "../../lib/solana-auditors-bootcamp/Capture-the-Flag/level-2/target/idl/level_2.json"
);

#[cfg(test)]
mod tests {
    use anchor_lang::ToAccountMetas;
    use anchor_lang::solana_program::pubkey::Pubkey;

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

    #[test]
    fn reveal_secret_client_metas_mark_both_users_as_signers() {
        let user1 = Pubkey::new_from_array([1u8; 32]);
        let user2 = Pubkey::new_from_array([2u8; 32]);
        let explorer1 = Pubkey::new_from_array([3u8; 32]);
        let explorer2 = Pubkey::new_from_array([4u8; 32]);

        let accounts = super::accounts::RevealSecret {
            user1,
            user2,
            explorer1_account: explorer1,
            explorer2_account: explorer2,
        };
        let metas = accounts.to_account_metas(None);

        let flags: Vec<(Pubkey, bool, bool)> = metas
            .iter()
            .map(|meta| (meta.pubkey, meta.is_signer, meta.is_writable))
            .collect();
        assert_eq!(
            flags,
            vec![
                (user1, true, false),
                (user2, true, false),
                (explorer1, false, true),
                (explorer2, false, true),
            ],
            "client mirror must mark both IDL signers as signers"
        );
    }
}
