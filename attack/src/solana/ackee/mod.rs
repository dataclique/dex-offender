//! Ackee Solana Bootcamp CTF solution scaffolds.
//!
//! Solve the challenges yourself! Level 1's shipped flow is the example
//! of how to interact with the Solana harness.

use ctf::solana::ackee::{level_1, level_2, level_3, level_4, level_5};

pub use ancient_vault_answer::check_ancient_vault_answer;
pub use monster_battle_answer::check_monster_battle_answer;

/// How a typed Ackee submission is stored locally.
pub trait AnswerPayload: Sized {
    /// Build the answer from the parts a player submits.
    fn from_parts(parts: Vec<String>) -> eyre::Result<Self>;

    /// Encode the answer for the checkout's local submission store.
    fn encode(self) -> eyre::Result<String>;

    /// Decode a previously saved submission.
    fn decode(saved: String) -> eyre::Result<Self>;
}

impl AnswerPayload for String {
    fn from_parts(mut parts: Vec<String>) -> eyre::Result<Self> {
        eyre::ensure!(parts.len() == 1, "this level takes exactly one answer");
        Ok(parts.pop().expect("length checked above"))
    }

    fn encode(self) -> eyre::Result<String> {
        Ok(self)
    }

    fn decode(saved: String) -> eyre::Result<Self> {
        Ok(saved)
    }
}

impl AnswerPayload for [String; 2] {
    fn from_parts(parts: Vec<String>) -> eyre::Result<Self> {
        eyre::ensure!(parts.len() == 2, "this level takes exactly two answers");
        let [first, second]: [String; 2] = parts
            .try_into()
            .map_err(|_| eyre::eyre!("length checked above"))?;
        Ok([first, second])
    }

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

/// What a player hands to `submit_answer!`: one string or a sequence of
/// strings, owned or borrowed.
pub trait AnswerParts {
    /// The submission as its ordered string parts.
    fn answer_parts(self) -> Vec<String>;
}

impl AnswerParts for String {
    fn answer_parts(self) -> Vec<String> {
        vec![self]
    }
}

impl AnswerParts for &str {
    fn answer_parts(self) -> Vec<String> {
        vec![self.to_owned()]
    }
}

impl<T: Into<String>, const N: usize> AnswerParts for [T; N] {
    fn answer_parts(self) -> Vec<String> {
        self.map(Into::into).to_vec()
    }
}

impl<T: Into<String>> AnswerParts for Vec<T> {
    fn answer_parts(self) -> Vec<String> {
        self.into_iter().map(Into::into).collect()
    }
}

impl<T: Into<String> + Clone> AnswerParts for &[T] {
    fn answer_parts(self) -> Vec<String> {
        self.iter().cloned().map(Into::into).collect()
    }
}

/// A target whose completion check takes a player-submitted answer.
pub trait AnswerLevel {
    /// The Ackee level number used to address its saved answer.
    const NUMBER: u8;

    /// Value the player submits for this level's completion check.
    type Answer: AnswerPayload;

    /// Store an answer for this target's level. The runner checks it after
    /// the level callback returns successfully. The number of strings must
    /// match what the level takes.
    fn submit_answer(answer: impl AnswerParts) -> eyre::Result<()> {
        let answer = Self::Answer::from_parts(answer.answer_parts())?;
        super::submit_answer(Self::NUMBER, answer.encode()?)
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
    fn answer_parts_accept_owned_and_borrowed_sequences() {
        use super::AnswerParts as _;

        let owned: [String; 2] = ["one".into(), "two".into()];
        let borrowed: [&str; 2] = ["one", "two"];
        let vector: Vec<&str> = vec!["one", "two"];
        let slice: &[&str] = &["one", "two"];
        assert_eq!(owned.answer_parts(), ["one", "two"]);
        assert_eq!(borrowed.answer_parts(), ["one", "two"]);
        assert_eq!(vector.answer_parts(), ["one", "two"]);
        assert_eq!(slice.answer_parts(), ["one", "two"]);
        assert_eq!("one".to_owned().answer_parts(), ["one"]);
        assert_eq!("one".answer_parts(), ["one"]);
    }

    #[test]
    fn an_answer_must_match_the_level_s_arity() -> eyre::Result<()> {
        use super::AnswerPayload as _;

        assert_eq!(String::from_parts(vec!["a".into()])?, "a");
        assert!(String::from_parts(vec!["a".into(), "b".into()]).is_err());
        assert_eq!(
            <[String; 2]>::from_parts(vec!["a".into(), "b".into()])?,
            ["a", "b"]
        );
        assert!(<[String; 2]>::from_parts(vec!["a".into()]).is_err());
        Ok(())
    }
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
