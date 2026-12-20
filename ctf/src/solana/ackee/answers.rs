//! Player answers for the Ackee levels and how the harness verifies them.
//!
//! A player submits through `submit_answer!` in their level scaffold. The
//! submission is stored under `.solana/answers`, one file per level, and the
//! runner verifies it with the level's own predicate. No plaintext of any
//! answer lives here: the single-secret levels are checked on chain, and the
//! two levels whose verifier is a public hash commitment are checked against
//! that commitment.

use std::io::Write;
use std::path::{Path, PathBuf};

use eyre::{WrapErr, ensure};

use super::{level_1, level_2, level_3, level_4, level_5};

/// Outcome of a level's completion check.
#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    /// The level is complete.
    Complete,
    /// The level is incomplete, and why.
    Pending(Pending),
}

/// Why a level is incomplete.
#[derive(Debug, PartialEq, Eq)]
pub enum Pending {
    /// No answer is on file for a level that needs one.
    NoSubmission,
    /// An answer is on file and the level's verifier rejects it; the
    /// string says how, without revealing the answer.
    Rejected(String),
    /// The answer is accepted; the chain state is not there yet.
    Objective,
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

/// Why a saved answer was rejected, in terms a player can act on without
/// being told the answer: what the submission looks like, and which check
/// turned it down.
pub fn rejection(answer: &str, verifier: &str) -> String {
    let mut shape = format!("{} bytes", answer.len());
    if answer.trim() != answer {
        shape.push_str(", with surrounding whitespace");
    }
    if answer.trim().chars().any(char::is_whitespace) {
        shape.push_str(", with whitespace inside");
    }
    if !answer.is_ascii() {
        shape.push_str(", with non-ASCII characters");
    }
    format!("the saved answer ({shape}) was rejected: {verifier}")
}

/// How a level's answer is stored on disk.
pub trait AnswerPayload: Sized {
    /// Build the answer from the parts a player submits.
    fn from_parts(parts: Vec<String>) -> eyre::Result<Self>;

    /// Encode the answer for the checkout's submission store.
    fn encode(self) -> eyre::Result<String>;

    /// Decode a previously saved submission.
    fn decode(saved: String) -> eyre::Result<Self>;
}

impl AnswerPayload for String {
    fn from_parts(mut parts: Vec<String>) -> eyre::Result<Self> {
        ensure!(parts.len() == 1, "this level takes exactly one answer");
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
        ensure!(parts.len() == 2, "this level takes exactly two answers");
        let [first, second]: [String; 2] = parts
            .try_into()
            .map_err(|_| eyre::eyre!("length checked above"))?;
        Ok([first, second])
    }

    fn encode(self) -> eyre::Result<String> {
        ensure!(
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

/// A level whose completion needs a player-submitted answer.
pub trait AnswerLevel {
    /// The Ackee level number used to address its saved answer.
    const NUMBER: u8;

    /// Value the player submits for this level's completion check.
    type Answer: AnswerPayload;

    /// Store an answer for this level. The runner checks it after the level
    /// callback returns successfully. The number of strings must match what
    /// the level takes.
    fn submit_answer(answer: impl AnswerParts) -> eyre::Result<()> {
        let answer = Self::Answer::from_parts(answer.answer_parts())?;
        submit_answer(Self::NUMBER, &answer.encode()?)
    }

    /// Load the latest submission for this level.
    fn typed_player_answer() -> eyre::Result<Option<Self::Answer>> {
        player_answer(Self::NUMBER)?.map(Self::Answer::decode).transpose()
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

fn answers_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../.solana/answers")
}

fn answer_path(dir: &Path, level: u8) -> PathBuf {
    dir.join(format!("ackee-level-{level}.txt"))
}

fn player_answer(level: u8) -> eyre::Result<Option<String>> {
    player_answer_in(&answers_dir(), level)
}

fn submit_answer(level: u8, answer: &str) -> eyre::Result<()> {
    submit_answer_in(&answers_dir(), level, answer)
}

fn player_answer_in(dir: &Path, level: u8) -> eyre::Result<Option<String>> {
    match std::fs::read_to_string(answer_path(dir, level)) {
        Ok(text) => {
            let answer = text.trim_end_matches(['\r', '\n']);
            Ok((!answer.is_empty()).then(|| answer.to_owned()))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error)
            .wrap_err_with(|| format!("read Ackee level {level} answer")),
    }
}

fn submit_answer_in(dir: &Path, level: u8, answer: &str) -> eyre::Result<()> {
    ensure!(
        matches!(level, 1..=5),
        "Ackee level {level} does not accept answers"
    );
    let answer = answer.trim_end_matches(['\r', '\n']);
    ensure!(!answer.is_empty(), "Ackee level {level} answer is empty");

    std::fs::create_dir_all(dir).wrap_err("create Ackee answer directory")?;
    let mut file = tempfile::NamedTempFile::new_in(dir)
        .wrap_err("create temporary Ackee answer file")?;
    file.write_all(answer.as_bytes()).wrap_err("write Ackee answer")?;
    file.persist(answer_path(dir, level))
        .map_err(|error| error.error)
        .wrap_err("save Ackee answer")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        AnswerLevel, AnswerParts, AnswerPayload, Check, Pending,
        player_answer_in, submit_answer_in,
    };

    #[test]
    fn submitted_answer_is_available_for_the_same_level() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("answers");
        assert_eq!(player_answer_in(&dir, 3)?, None);

        submit_answer_in(&dir, 3, " synthetic answer €\r\n")?;
        assert_eq!(
            player_answer_in(&dir, 3)?.as_deref(),
            Some(" synthetic answer €"),
            "a submitted answer must be readable by the runner"
        );
        assert_eq!(player_answer_in(&dir, 4)?, None);

        submit_answer_in(&dir, 3, "replacement")?;
        assert_eq!(player_answer_in(&dir, 3)?.as_deref(), Some("replacement"));
        Ok(())
    }

    #[test]
    fn level_one_submission_persists_both_parts() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        let answer =
            ["first synthetic part".to_owned(), "line two\n".to_owned()];
        submit_answer_in(temp.path(), 1, &answer.clone().encode()?)?;
        assert_eq!(
            <[String; 2]>::decode(
                player_answer_in(temp.path(), 1)?
                    .expect("saved level one answer"),
            )?,
            answer
        );
        Ok(())
    }

    #[test]
    fn empty_submission_preserves_the_previous_answer() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path();
        submit_answer_in(dir, 4, "previous")?;

        assert!(submit_answer_in(dir, 4, "\r\n").is_err());
        assert_eq!(player_answer_in(dir, 4)?.as_deref(), Some("previous"));
        Ok(())
    }

    #[test]
    fn every_ackee_level_accepts_submissions() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        for level in 1..=5 {
            submit_answer_in(temp.path(), level, "synthetic answer")?;
        }
        Ok(())
    }

    #[test]
    fn a_level_without_answer_submission_is_rejected() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("answers");

        assert!(submit_answer_in(&dir, 6, "synthetic answer").is_err());
        assert!(!dir.exists());
        Ok(())
    }

    #[test]
    fn a_failed_write_is_reported() -> eyre::Result<()> {
        let file = tempfile::NamedTempFile::new()?;
        let error = submit_answer_in(file.path(), 5, "synthetic answer")
            .expect_err("an answer directory cannot be a regular file");
        assert!(error.to_string().contains("create Ackee answer directory"));
        Ok(())
    }

    #[test]
    fn answer_parts_accept_owned_and_borrowed_sequences() {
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
    fn every_level_targets_its_own_answer_file() {
        fn file_for<T: AnswerLevel>() -> String {
            format!("ackee-level-{}.txt", T::NUMBER)
        }
        assert_eq!(file_for::<super::level_1::Target>(), "ackee-level-1.txt");
        assert_eq!(file_for::<super::level_2::Target>(), "ackee-level-2.txt");
        assert_eq!(file_for::<super::level_3::Target>(), "ackee-level-3.txt");
        assert_eq!(file_for::<super::level_4::Target>(), "ackee-level-4.txt");
        assert_eq!(file_for::<super::level_5::Target>(), "ackee-level-5.txt");
    }

    /// The check results the runner distinguishes, so a rejected answer is
    /// never reported like a missing one.
    #[test]
    fn pending_states_are_distinct() {
        let none = Check::Pending(Pending::NoSubmission);
        let rejected = Check::Pending(Pending::Rejected(String::new()));
        let objective = Check::Pending(Pending::Objective);
        assert_ne!(none, rejected);
        assert_ne!(rejected, objective);
        assert_ne!(Check::Complete, none);
    }
}
