use ctf::solana::ackee::{level_1, level_2, level_3, level_4, level_5};
use std::fmt::Debug;

#[test]
fn every_ackee_account_binding_implements_debug() {
    fn assert_debug<T: Debug>() {}

    assert_debug::<level_1::state::AncientVault>();
    assert_debug::<level_2::state::Explorer>();
    assert_debug::<level_3::state::Faction>();
    assert_debug::<level_4::state::Escrow>();
    assert_debug::<level_5::state::Escrow>();
}
