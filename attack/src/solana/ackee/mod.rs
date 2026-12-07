//! Ackee Solana Bootcamp CTF solution scaffolds.
//!
//! Solve the challenges yourself! Level 1's shipped flow is the example
//! of how to interact with the Solana harness.

use ctf::solana::ackee::{level_3, level_4, level_5};

/// A target whose completion check takes a player-submitted answer.
pub trait AnswerLevel {
    /// The Ackee level number used to address its saved answer.
    const NUMBER: u8;

    /// Store an answer for this target's level. The runner checks it after
    /// the level callback returns successfully.
    fn submit_answer(answer: impl AsRef<str>) -> eyre::Result<()> {
        super::submit_answer(Self::NUMBER, answer)
    }

    /// Load the latest submission for this target's level.
    fn player_answer() -> Option<String> {
        super::player_answer(Self::NUMBER)
    }
}

impl AnswerLevel for level_3::Target {
    const NUMBER: u8 = 3;
}

impl AnswerLevel for level_4::Target {
    const NUMBER: u8 = 4;
}

impl AnswerLevel for level_5::Target {
    const NUMBER: u8 = 5;
}

#[allow(unused_macros, reason = "players call this from their level scaffold")]
macro_rules! submit_answer {
    ($answer:expr $(,)?) => {
        <Target as $crate::solana::ackee::AnswerLevel>::submit_answer($answer)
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
    fn submission_uses_the_scaffolds_target_type() {
        let errors = [
            {
                use ctf::solana::ackee::level_3::Target;
                submit_answer!("").expect_err("empty answers are rejected")
            },
            {
                use ctf::solana::ackee::level_4::Target;
                submit_answer!("").expect_err("empty answers are rejected")
            },
            {
                use ctf::solana::ackee::level_5::Target;
                submit_answer!("").expect_err("empty answers are rejected")
            },
        ];
        assert_eq!(
            errors.map(|error| error.to_string()),
            [
                "Ackee level 3 answer is empty",
                "Ackee level 4 answer is empty",
                "Ackee level 5 answer is empty",
            ]
        );
    }
}
