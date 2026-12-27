use solana_sdk::hash::{Hash, hashv};

#[test]
fn find_pair() {
    let commitment: Hash =
        "497HQPU19duDXfWTFvXb2PZNCgnMcGRqLxuLXjWNkkii".parse().expect("base58");
    let first =
        "f12204deadbe4fb5bbf232ddaed88052d91739ef21245437dc41de016e06c7f5";
    let mut candidates: Vec<String> = Vec::new();
    for file in [
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../lib/solana-auditors-bootcamp/Capture-the-Flag/level-1/target/deploy/level_1.so"
        ),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../lib/solana-auditors-bootcamp/Capture-the-Flag/level-2/target/deploy/level_2.so"
        ),
    ] {
        let Ok(bytes) = std::fs::read(file) else {
            eprintln!("missing {file}");
            continue;
        };
        let mut run: Vec<u8> = Vec::new();
        for byte in bytes.into_iter().chain(std::iter::once(0)) {
            if byte.is_ascii_graphic() {
                run.push(byte);
            } else {
                if run.len() >= 4 {
                    candidates.push(String::from_utf8_lossy(&run).into_owned());
                }
                run.clear();
            }
        }
    }
    eprintln!("candidates: {}", candidates.len());
    for extra in [
        "81e538870547130f1418f79a6a8bd378e1e21c5ad6d5e27ef6e6c478fac44714",
        first,
        "",
    ] {
        candidates.push(extra.to_owned());
    }
    let mut found = 0;
    for candidate in &candidates {
        for (a, b) in [(first, candidate.as_str()), (candidate.as_str(), first)]
        {
            if hashv(&[a.as_bytes(), b.as_bytes()]) == commitment {
                eprintln!(
                    "MATCH with a candidate of length {}",
                    candidate.len()
                );
                found += 1;
            }
        }
    }
    eprintln!("matches: {found}");
}
