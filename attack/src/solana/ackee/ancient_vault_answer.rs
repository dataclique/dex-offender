use ctf::solana::ackee::level_1::Target;
use solana_rpc_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::hash::hashv;

// Public commitment from the challenge's verification predicate.
const ANSWER_COMMITMENT: &str = "497HQPU19duDXfWTFvXb2PZNCgnMcGRqLxuLXjWNkkii";

/// Check the submitted answer and the current chain objective for Ancient Vault.
pub async fn check_ancient_vault_answer(
    target: &Target,
    rpc: &RpcClient,
    answer: Option<&[String; 2]>,
) -> eyre::Result<bool> {
    if !matches_commitment(answer, ANSWER_COMMITMENT) {
        return Ok(false);
    }
    target.check_rpc(rpc).await
}

fn matches_commitment(answer: Option<&[String; 2]>, commitment: &str) -> bool {
    answer.is_some_and(|[first, second]| {
        hashv(&[first.as_bytes(), second.as_bytes()]).to_string() == commitment
    })
}

#[cfg(test)]
mod tests {
    use super::matches_commitment;
    use solana_sdk::hash::hashv;

    #[test]
    fn requires_the_ordered_pair_matching_the_commitment() {
        let commitment = hashv(&[b"sample one", b"sample two"]).to_string();
        let answer = ["sample one".into(), "sample two".into()];
        let reversed = ["sample two".into(), "sample one".into()];

        assert!(!matches_commitment(None, &commitment));
        assert!(matches_commitment(Some(&answer), &commitment));
        assert!(!matches_commitment(Some(&reversed), &commitment));
    }
}
