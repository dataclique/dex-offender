//! Ackee Solana Bootcamp CTF solution scaffolds.
//!
//! Solve the challenges yourself! Level 1's shipped flow is the example
//! of how to interact with the Solana harness.

pub mod clanker;

/// Submit this level's answer from inside `attack()`. The level and the
/// answer's shape come from the scaffold's `Target` type: level 1 takes two
/// strings, levels 2-5 take one. Write the answer as a bracketed list
/// (`["a", value]`) and each part may be a literal or an owned `String` in
/// any order; a single `String`, `&str`, `Vec` or slice of one string type
/// also works. The harness in `ctf` stores and verifies the answer; nothing
/// about what the answer should be lives here.
#[allow(unused_macros, reason = "players call this from their level scaffold")]
macro_rules! submit_answer {
    ([$($part:expr),* $(,)?]) => {
        <Target as ctf::solana::ackee::AnswerLevel>::submit_answer([
            $(Into::<String>::into($part)),*
        ])
    };
    ($answer:expr $(,)?) => {
        <Target as ctf::solana::ackee::AnswerLevel>::submit_answer($answer)
    };
}

pub mod hack1_ancient_vault;
pub mod hack2_monster_battle;
pub mod hack3_hidden_faction;
pub mod hack4_vesting;
pub mod hack5_guardian_escrow;

#[cfg(test)]
mod tests {
    #[test]
    fn the_macro_takes_the_level_and_answer_shape_from_the_scaffold() {
        // Every case is rejected before anything is written, so these run
        // against no chain and touch no saved answer.
        let errors = [
            {
                use ctf::solana::ackee::level_1::Target;
                submit_answer!(["", ""]).expect_err("empty parts are rejected")
            },
            {
                use ctf::solana::ackee::level_1::Target;
                submit_answer!(vec!["only one"])
                    .expect_err("one part is rejected for level 1")
            },
            {
                use ctf::solana::ackee::level_2::Target;
                submit_answer!("").expect_err("empty answer is rejected")
            },
            {
                use ctf::solana::ackee::level_3::Target;
                submit_answer!("").expect_err("empty answer is rejected")
            },
            {
                use ctf::solana::ackee::level_4::Target;
                submit_answer!("").expect_err("empty answer is rejected")
            },
            {
                use ctf::solana::ackee::level_5::Target;
                submit_answer!("").expect_err("empty answer is rejected")
            },
        ];
        assert_eq!(
            errors.map(|error| error.to_string()),
            [
                "expected two nonempty strings",
                "this level takes exactly two answers",
                "Ackee level 2 answer is empty",
                "Ackee level 3 answer is empty",
                "Ackee level 4 answer is empty",
                "Ackee level 5 answer is empty",
            ]
        );
    }

    /// A bracketed answer may mix borrowed and owned parts, the way a
    /// scaffold holds a literal next to a value read from the chain.
    #[test]
    fn a_bracketed_answer_mixes_borrowed_and_owned_parts() {
        let owned = String::new();
        let rejected = "expected two nonempty strings";
        {
            use ctf::solana::ackee::level_1::Target;
            let errors = [
                submit_answer!(["", owned.clone()]).expect_err(rejected),
                submit_answer!(["", owned.as_str()]).expect_err(rejected),
                submit_answer!([owned.as_str(), ""]).expect_err(rejected),
                submit_answer!([owned, ""]).expect_err(rejected),
                submit_answer!(["", ""]).expect_err(rejected),
            ];
            assert!(
                errors.iter().all(|error| format!("{error:#}") == rejected)
            );
        }
    }
}
