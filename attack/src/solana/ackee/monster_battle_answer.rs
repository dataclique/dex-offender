use ctf::solana::ackee::level_2::Target;
use solana_rpc_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::hash::hash;

// Public commitment from the next level's verification predicate: level 3
// accepts this secret in `show_faction_secret`.
const ANSWER_COMMITMENT: &str = "DBt7KP4YFHmEGKCqKVDdYDDaqLdYhd3CnqkEQpKWdrBT";

/// Check the submitted answer and the current chain objective for Monster
/// Battle.
pub async fn check_monster_battle_answer(
    target: &Target,
    rpc: &RpcClient,
    answer: Option<&str>,
) -> eyre::Result<bool> {
    if !matches_commitment(answer, ANSWER_COMMITMENT) {
        return Ok(false);
    }
    target.check_rpc(rpc).await
}

fn matches_commitment(answer: Option<&str>, commitment: &str) -> bool {
    answer
        .is_some_and(|answer| hash(answer.as_bytes()).to_string() == commitment)
}

#[cfg(test)]
mod tests {
    use super::matches_commitment;
    use solana_sdk::hash::hash;

    #[test]
    fn requires_the_answer_matching_the_commitment() {
        let commitment = hash(b"synthetic answer").to_string();
        assert!(!matches_commitment(None, &commitment));
        assert!(!matches_commitment(Some("different"), &commitment));
        assert!(matches_commitment(Some("synthetic answer"), &commitment));
    }
}
