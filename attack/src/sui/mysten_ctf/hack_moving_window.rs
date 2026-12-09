//! mysten-ctf moving_window solution — practice stub (no answer).
//!
//! `extract_flag` mints a Flag only inside limited windows of each
//! hour. When to submit is the answer — intentionally not implemented.
#![allow(unused)]

use ctf::sui::mysten_ctf::moving_window::Target;

pub async fn attack(
    _target: &Target,
    _offender: &ctf::sui::SuiActor,
    _localnet: &ctf::sui::SuiLocalnet,
) -> eyre::Result<()> {
    eyre::bail!("practice stub — time the extract_flag call")
}
