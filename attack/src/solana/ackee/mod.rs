//! Ackee Solana Bootcamp CTF solution scaffolds.
//!
//! Solve the challenges yourself! Level 1's shipped flow is the example
//! of how to interact with the Solana harness.

use ctf::solana::ackee::{level_1, level_2, level_3, level_4, level_5};

pub use ancient_vault_answer::check_ancient_vault_answer;
pub use monster_battle_answer::check_monster_battle_answer;

/// How a typed Ackee submission is stored locally.
pub trait AnswerPayload: Sized {
    /// Encode the answer for the checkout's local submission store.
    fn encode(self) -> eyre::Result<String>;

    /// Decode a previously saved submission.
    fn decode(saved: String) -> eyre::Result<Self>;
}

impl AnswerPayload for String {
    fn encode(self) -> eyre::Result<String> {
        Ok(self)
    }

    fn decode(saved: String) -> eyre::Result<Self> {
        Ok(saved)
    }
}

impl AnswerPayload for [String; 2] {
    fn encode(self) -> eyre::Result<String> {
        eyre::ensure!(
            self.iter().all(|part| !part.is_empty()),
            "expected two nonempty strings"
        );
        Ok(serde_json::to_string(&self)?)
    }

    fn decode(saved: String) -> eyre::Result<Self> {
        serde_json::from_str(&saved).map_err(|_| {
            eyre::eyre!("expected an answer containing two strings")
        })
    }
}

/// A target whose completion check takes a player-submitted answer.
pub trait AnswerLevel {
    /// The Ackee level number used to address its saved answer.
    const NUMBER: u8;

    /// Value the player submits for this level's completion check.
    type Answer: AnswerPayload;

    /// Store an answer for this target's level. The runner checks it after
    /// the level callback returns successfully.
    fn submit_answer(answer: impl Into<Self::Answer>) -> eyre::Result<()> {
        super::submit_answer(Self::NUMBER, answer.into().encode()?)
    }

    /// Load the saved text used by the single-string verifiers.
    fn player_answer() -> Option<String> {
        super::player_answer(Self::NUMBER)
    }

    /// Decode the latest submission into this target's answer type.
    fn typed_player_answer() -> eyre::Result<Option<Self::Answer>> {
        Self::player_answer().map(Self::Answer::decode).transpose()
    }
}

impl AnswerLevel for level_1::Target {
    const NUMBER: u8 = 1;
    type Answer = [String; 2];
}

impl AnswerLevel for level_2::Target {
    const NUMBER: u8 = 2;
    type Answer = String;
}

impl AnswerLevel for level_3::Target {
    const NUMBER: u8 = 3;
    type Answer = String;
}

impl AnswerLevel for level_4::Target {
    const NUMBER: u8 = 4;
    type Answer = String;
}

impl AnswerLevel for level_5::Target {
    const NUMBER: u8 = 5;
    type Answer = String;
}

#[allow(unused_macros, reason = "players call this from their level scaffold")]
macro_rules! submit_answer {
    ($answer:expr $(,)?) => {
        <Target as $crate::solana::ackee::AnswerLevel>::submit_answer($answer)
    };
}

mod ancient_vault_answer;
mod monster_battle_answer;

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
